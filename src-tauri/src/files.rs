use crate::workspace::{err, Result, Scope, Workspace};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};

pub const LIMIT: u64 = 32 * 1024 * 1024;
pub(crate) fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Serialize)]
pub struct Document {
    pub text: String,
    pub version: String,
    pub bom: bool,
    pub eol: String,
    pub readonly: Option<String>,
}

pub fn read(path: &Path) -> Result<Document> {
    let meta = fs::metadata(path).map_err(err)?;
    if !meta.is_file() {
        return Err("请选择文本文件".into());
    }
    if meta.len() > LIMIT {
        return Err("文件超过当前 32 MiB 打开上限".into());
    }
    let bytes = fs::read(path).map_err(err)?;
    let version = digest(&bytes);
    let bom = bytes.starts_with(b"\xef\xbb\xbf");
    let content = if bom { &bytes[3..] } else { &bytes };
    let mut reason = if meta.permissions().readonly() {
        Some("磁盘文件只读")
    } else {
        None
    };
    let text = if content.contains(&0) {
        reason = Some("二进制文件，仅显示摘要");
        format!("{} 字节，无法以文本方式编辑。", bytes.len())
    } else {
        if std::str::from_utf8(content).is_err() {
            reason = Some("非 UTF-8 文件，仅供预览");
        }
        String::from_utf8_lossy(content).into_owned()
    };
    let crlf = text.matches("\r\n").count();
    let lf = text.matches('\n').count();
    let cr = text.matches('\r').count();
    if cr != crlf || (crlf > 0 && lf > crlf) {
        reason = Some("混合或不支持的换行符");
    }
    Ok(Document {
        text,
        version,
        bom,
        eol: if crlf > 0 { "CRLF" } else { "LF" }.into(),
        readonly: reason.map(String::from),
    })
}

pub fn save(
    ws: &Workspace,
    scope: &Scope,
    path: &str,
    version: &str,
    text: &str,
    bom: bool,
) -> Result<String> {
    if text.contains('\0') || text.len() + if bom { 3 } else { 0 } > LIMIT as usize {
        return Err("内容含空字节或超过 32 MiB".into());
    }
    let fresh = version.is_empty();
    let target = if fresh {
        ws.destination(scope, path)?
    } else {
        ws.resolve(scope, path, true)?
    };
    let mut tmp =
        tempfile::NamedTempFile::new_in(target.parent().ok_or("无法定位父目录")?).map_err(err)?;
    let mut bytes = Vec::with_capacity(text.len() + 3);
    if bom {
        bytes.extend_from_slice(b"\xef\xbb\xbf");
    }
    bytes.extend_from_slice(text.as_bytes());
    tmp.write_all(&bytes).map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    if fresh {
        tmp.persist_noclobber(target).map_err(err)?;
    } else {
        let current = read(&ws.resolve(scope, path, true)?)?;
        if current.version != version {
            return Err("文件已被外部修改。请重新加载或另存为，内存中的修改已保留。".into());
        }
        if let Some(msg) = current.readonly {
            return Err(msg);
        }
        if current.bom != bom {
            return Err("文件编码标记发生变化".into());
        }
        tmp.persist(target).map_err(err)?;
    }
    Ok(digest(&bytes))
}
