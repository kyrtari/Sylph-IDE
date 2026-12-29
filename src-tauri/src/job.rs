use std::{
    io::{self, Read},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Default, Debug)]
pub struct Captured {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

#[cfg(windows)]
mod platform {
    use std::{
        ffi::c_void,
        io,
        mem::size_of,
        os::windows::io::AsRawHandle,
        os::windows::process::CommandExt,
        process::{Child, Command},
        ptr::{null, null_mut},
    };

    type Handle = *mut c_void;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CREATE_SUSPENDED: u32 = 0x0000_0004;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: u32 = 9;

    #[repr(C)]
    #[derive(Default)]
    struct BasicLimitInformation {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[repr(C)]
    #[derive(Default)]
    struct ExtendedLimitInformation {
        basic_limit_information: BasicLimitInformation,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(attrs: *mut c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(job: Handle, class: u32, info: *mut c_void, len: u32) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn TerminateJobObject(job: Handle, exit_code: u32) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtResumeProcess(process: Handle) -> i32;
    }

    pub struct Job {
        handle: Handle,
    }

    // The job handle is an owned kernel handle and is safe to pass between threads.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Drop for Job {
        fn drop(&mut self) {
            if !self.handle.is_null() {
                unsafe {
                    CloseHandle(self.handle);
                }
            }
        }
    }

    impl Job {
        pub fn terminate(&self) {
            if !self.handle.is_null() {
                unsafe {
                    TerminateJobObject(self.handle, 1);
                }
            }
        }
    }

    pub fn spawn(cmd: &mut Command) -> io::Result<(Child, Job)> {
        cmd.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED);
        let mut child = cmd.spawn()?;
        unsafe {
            let handle = CreateJobObjectW(null_mut(), null());
            if handle.is_null() {
                let error = io::Error::last_os_error();
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            let job = Job { handle };
            let mut info = ExtendedLimitInformation::default();
            info.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                job.handle,
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                &mut info as *mut _ as *mut c_void,
                size_of::<ExtendedLimitInformation>() as u32,
            ) == 0
            {
                let error = io::Error::last_os_error();
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            let process = child.as_raw_handle() as Handle;
            if AssignProcessToJobObject(job.handle, process) == 0 {
                let error = io::Error::last_os_error();
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            let status = NtResumeProcess(process);
            if status < 0 {
                let error = io::Error::other(format!("无法恢复子进程执行 (NTSTATUS {status:#x})"));
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            Ok((child, job))
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::{
        io,
        process::{Child, Command},
    };

    pub struct Job;

    impl Job {
        pub fn terminate(&self) {}
    }

    pub fn spawn(cmd: &mut Command) -> io::Result<(Child, Job)> {
        Ok((cmd.spawn()?, Job))
    }
}

pub use platform::spawn;
pub use platform::Job;

fn read_all<R: io::Read>(pipe: Option<R>) -> String {
    let Some(mut pipe) = pipe else {
        return String::new();
    };
    let mut bytes = Vec::new();
    let _ = (&mut pipe).take(4 * 1024 * 1024).read_to_end(&mut bytes);
    let _ = io::copy(&mut pipe, &mut io::sink());
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn run_capture(
    mut cmd: Command,
    timeout: Duration,
    cancel: &std::sync::atomic::AtomicBool,
) -> io::Result<Captured> {
    let stopped = || cancel.load(std::sync::atomic::Ordering::SeqCst);
    if stopped() {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "探测已取消"));
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let (mut child, job) = spawn(&mut cmd)?;
    let stdout = std::thread::spawn({
        let pipe = child.stdout.take();
        move || read_all(pipe)
    });
    let stderr = std::thread::spawn({
        let pipe = child.stderr.take();
        move || read_all(pipe)
    });
    let start = Instant::now();
    let mut timed_out = false;
    let code = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) => {
                if stopped() || start.elapsed() >= timeout {
                    timed_out = true;
                    job.terminate();
                    let _ = child.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    // A launcher can exit before descendants close inherited pipe handles.
    job.terminate();
    let stdout = stdout.join().unwrap_or_default();
    let stderr = stderr.join().unwrap_or_default();
    Ok(Captured {
        code,
        stdout,
        stderr,
        timed_out,
    })
}
