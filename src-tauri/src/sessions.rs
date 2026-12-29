//! Long-lived interactive sessions have separate input queues and lifetimes from builds.
use crate::{
    environment::EnvSnapshot,
    workspace::{err, Result},
};
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde::Serialize;
use std::{
    io::{ErrorKind, Read, Write},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Serialize, Debug)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Event {
    Data { bytes: Vec<u8> },
    Exit { message: String },
}
pub type Emit = Box<dyn Fn(Event) -> bool + Send>;
pub enum Input {
    Write(Vec<u8>),
    Resize(u16, u16),
}
struct Worker {
    id: String,
    stop: Arc<AtomicBool>,
    input: SyncSender<Input>,
    thread: JoinHandle<()>,
}
impl Worker {
    fn close(self) {
        self.stop.store(true, Ordering::Release);
        drop(self.input);
        let _ = self.thread.join();
    }
}

#[derive(Default)]
pub struct Slot(Mutex<Option<Worker>>);
impl Slot {
    // Reserve before spawning a shell or opening a port. A rejected request
    // must never have side effects on the existing session or device.
    fn reserve(&self) -> Result<std::sync::MutexGuard<'_, Option<Worker>>> {
        let slot = self.0.lock().map_err(err)?;
        if slot.as_ref().is_some_and(|s| !s.thread.is_finished()) {
            return Err("请先结束当前会话".into());
        }
        Ok(slot)
    }

    fn start<F>(
        mut slot: std::sync::MutexGuard<'_, Option<Worker>>,
        id: String,
        emit: Emit,
        run: F,
    ) -> Result<()>
    where
        F: FnOnce(&Receiver<Input>, &AtomicBool, &Emit) -> Result<String> + Send + 'static,
    {
        let (input, rx) = mpsc::sync_channel(128);
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let thread = thread::spawn(move || {
            let message = run(&rx, &signal, &emit).unwrap_or_else(|e| format!("会话错误 · {e}"));
            emit(Event::Exit { message });
        });
        *slot = Some(Worker {
            id,
            input,
            stop,
            thread,
        });
        Ok(())
    }
    pub fn send(&self, id: &str, input: Input) -> Result<()> {
        let slot = self.0.lock().map_err(err)?;
        let worker = slot.as_ref().filter(|s| s.id == id).ok_or("会话已结束")?;
        worker
            .input
            .try_send(input)
            .map_err(|_| "输入队列已满或会话已关闭".into())
    }
    pub fn close(&self, id: Option<&str>) {
        if let Ok(mut slot) = self.0.lock() {
            if slot.as_ref().is_some_and(|w| id.is_none_or(|v| v == w.id)) {
                if let Some(worker) = slot.take() {
                    worker.close();
                }
            }
        }
    }
}

#[derive(Default)]
pub struct Sessions {
    pub terminal: Slot,
    pub serial: Slot,
}
impl Sessions {
    pub fn shutdown(&self) {
        self.terminal.close(None);
        self.serial.close(None);
    }
    pub fn slot(&self, kind: &str) -> Result<&Slot> {
        match kind {
            "terminal" => Ok(&self.terminal),
            "serial" => Ok(&self.serial),
            _ => Err("未知会话类型".into()),
        }
    }
}
impl Drop for Sessions {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        cols: cols.clamp(2, 800),
        rows: rows.clamp(2, 400),
        pixel_width: 0,
        pixel_height: 0,
    }
}

pub fn terminal(
    slot: &Slot,
    id: String,
    root: &Path,
    env: Option<&EnvSnapshot>,
    cols: u16,
    rows: u16,
    emit: Emit,
) -> Result<()> {
    let shell =
        std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("缺少 Windows 系统目录")?)
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    if !shell.is_file() {
        return Err("未找到 Windows PowerShell".into());
    }
    let mut cmd = CommandBuilder::new(&shell);
    cmd.args(["-NoLogo", "-NoProfile"]);
    cmd.cwd(root);
    if let Some(snapshot) = env {
        // Copy only Sylph's child-process overrides, including removed variables.
        let configured =
            crate::environment::build_command(snapshot, &shell.to_string_lossy(), &[], root);
        for (key, value) in configured.get_envs() {
            if let Some(value) = value {
                cmd.env(key, value)
            } else {
                cmd.env_remove(key)
            }
        }
    }
    let reservation = slot.reserve()?;
    let pty = native_pty_system().openpty(size(cols, rows)).map_err(err)?;
    let mut reader = pty.master.try_clone_reader().map_err(err)?;
    let mut writer = pty.master.take_writer().map_err(err)?;
    let mut child = pty.slave.spawn_command(cmd).map_err(err)?;
    drop(pty.slave);
    Slot::start(reservation, id, emit, move |input, stop, send| {
        let (out, rx) = mpsc::sync_channel(32);
        let reading = thread::spawn(move || {
            let mut buf = [0; 8192];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || out.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        let run = || -> Result<String> {
            while !stop.load(Ordering::Acquire) {
                for event in input.try_iter().take(32) {
                    match event {
                        Input::Write(bytes) => writer.write_all(&bytes).map_err(err)?,
                        Input::Resize(cols, rows) => {
                            pty.master.resize(size(cols, rows)).map_err(err)?
                        }
                    }
                }
                match rx.recv_timeout(Duration::from_millis(12)) {
                    Ok(mut bytes) => {
                        for more in rx.try_iter().take(7) {
                            bytes.extend(more);
                        }
                        if !send(Event::Data { bytes }) {
                            break;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if let Some(status) = child.try_wait().map_err(err)? {
                            return Ok(format!("PowerShell 已退出 · {}", status.exit_code()));
                        }
                    }
                }
            }
            Ok("终端已关闭".into())
        };
        let mut run = run;
        let result = run();
        let _ = child.kill();
        let _ = child.wait();
        drop(rx);
        drop(writer);
        drop(pty.master);
        let _ = reading.join();
        result
    })
}

#[derive(Serialize)]
pub struct Port {
    pub name: String,
    pub label: String,
}
pub fn ports() -> Result<Vec<Port>> {
    let mut ports: Vec<_> = serialport::available_ports()
        .map_err(err)?
        .into_iter()
        .map(|p| {
            let label = match p.port_type {
                serialport::SerialPortType::UsbPort(usb) => format!(
                    "{} · {:04X}:{:04X} {}",
                    usb.product.unwrap_or_default(),
                    usb.vid,
                    usb.pid,
                    usb.serial_number.unwrap_or_default()
                ),
                _ => String::new(),
            };
            Port {
                name: p.port_name,
                label,
            }
        })
        .collect();
    ports.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(ports)
}

pub fn serial(slot: &Slot, id: String, port: String, baud: u32, emit: Emit) -> Result<()> {
    if !(50..=4_000_000).contains(&baud) {
        return Err("波特率超出范围".into());
    }
    let reservation = slot.reserve()?;
    if !ports()?.iter().any(|p| p.name == port) {
        return Err("所选串口已断开，请刷新并重新选择".into());
    }
    let mut device = serialport::new(&port, baud)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None)
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(Duration::from_millis(35))
        .open()
        .map_err(|e| format!("无法打开 {port}，请检查是否被占用或已断开 · {e}"))?;
    Slot::start(reservation, id, emit, move |input, stop, send| {
        serial_stream(&mut device, input, stop, send)
    })
}

fn serial_stream(
    device: &mut (impl Read + Write),
    input: &Receiver<Input>,
    stop: &AtomicBool,
    send: &Emit,
) -> Result<String> {
    let mut buf = [0; 4096];
    while !stop.load(Ordering::Acquire) {
        for request in input.try_iter().take(16) {
            if let Input::Write(bytes) = request {
                device.write_all(&bytes).map_err(err)?;
            }
        }
        match device.read(&mut buf) {
            Ok(0) => return Err("串口连接已中断".into()),
            Ok(n) => {
                if !send(Event::Data {
                    bytes: buf[..n].to_vec(),
                }) {
                    break;
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(format!("串口断开或读取失败 · {e}")),
        }
    }
    Ok("串口已断开".into())
}

pub fn export(text: String) -> Result<Option<String>> {
    if text.len() > 8 * 1024 * 1024 {
        return Err("导出内容过大".into());
    }
    let Some(file) = rfd::FileDialog::new()
        .set_file_name("sylph-serial.log")
        .add_filter("串口日志", &["log", "txt"])
        .save_file()
    else {
        return Ok(None);
    };
    std::fs::write(&file, text).map_err(err)?;
    Ok(Some(file.display().to_string()))
}

#[test]
fn duplicate_session_and_stale_close_are_isolated() {
    let slot = Slot::default();
    let reservation = slot.reserve().unwrap();
    Slot::start(
        reservation,
        "current".into(),
        Box::new(|_| true),
        |rx, _, _| {
            while rx.recv().is_ok() {}
            Ok("closed".into())
        },
    )
    .unwrap();
    slot.close(Some("old"));
    assert!(slot.reserve().is_err());
    assert!(slot.send("old", Input::Write(vec![])).is_err());
    slot.close(Some("current"));
    assert!(slot.reserve().is_ok());
}

#[test]
fn simulated_serial_write_read_unplug() {
    struct Fake {
        tx: Vec<u8>,
        seen: bool,
    }
    impl Write for Fake {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.tx.extend(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Read for Fake {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            if self.seen {
                return Err(ErrorKind::BrokenPipe.into());
            }
            self.seen = true;
            b[..5].copy_from_slice(b"ECU_A");
            Ok(5)
        }
    }
    let mut fake = Fake {
        tx: vec![],
        seen: false,
    };
    let (tx, rx) = mpsc::channel();
    tx.send(Input::Write(b"ping".to_vec())).unwrap();
    let send: Emit = Box::new(|event| {
        assert!(matches!(event,Event::Data{bytes} if bytes==b"ECU_A"));
        true
    });
    assert!(
        serial_stream(&mut fake, &rx, &AtomicBool::new(false), &send)
            .unwrap_err()
            .contains("断开")
    );
    assert_eq!(fake.tx, b"ping");
    assert!(fake.seen);
}
