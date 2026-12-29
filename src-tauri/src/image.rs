//! Strict checks for the first supported flash flow: ARM ELF32 and Intel HEX.
use crate::{
    build::regular,
    workspace::{err, Result},
};
use std::{fs, path::Path};

pub fn runner(path: &Path) -> Option<String> {
    if !regular(path) {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    // Only accept the generated default and output names. A list of available
    // runners does not tell us which runner west actually selected.
    let field = |key: &str| {
        let mut values = text
            .lines()
            .filter_map(|line| line.trim().strip_prefix(key))
            .map(|v| v.trim().trim_matches(['"', '\'']));
        let value = values.next()?;
        (values.next().is_none() && !value.is_empty()).then_some(value)
    };
    if field("elf_file:")? != "zephyr.elf" || field("hex_file:")? != "zephyr.hex" {
        return None;
    }
    Some(field("flash-runner:")?.to_owned())
}

fn u16le(data: &[u8], pos: usize) -> usize {
    u16::from_le_bytes([data[pos], data[pos + 1]]) as usize
}
fn u32le(data: &[u8], pos: usize) -> usize {
    u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap()) as usize
}

// objcopy uses physical load addresses and omits inter-section padding.
fn load_sections(elf: &[u8]) -> Result<Vec<(usize, &[u8])>> {
    if elf.len() < 52
        || !elf.starts_with(b"\x7fELF\x01\x01")
        || u16le(elf, 16) != 2
        || u16le(elf, 18) != 40
    {
        return Err("当前仅能核对 ARM ELF32 小端可执行镜像".into());
    }
    let table = |start: usize, size: usize, count: usize, minimum: usize| {
        if size < minimum || count > 8192 {
            return Err("ELF 表结构异常");
        }
        elf.get(start..start + size * count)
            .map(|s| s.chunks_exact(size))
            .ok_or("ELF 表越界")
    };
    let ph = table(u32le(elf, 28), u16le(elf, 42), u16le(elf, 44), 32)?;
    let sh = table(u32le(elf, 32), u16le(elf, 46), u16le(elf, 48), 40)?;
    let segments: Vec<_> = ph.filter(|p| u32le(p, 0) == 1).collect();
    let mut ranges = Vec::new();
    for s in sh {
        let size = u32le(s, 20);
        if u32le(s, 8) & 2 == 0 || u32le(s, 4) == 8 || size == 0 {
            continue;
        }
        let off = u32le(s, 16);
        let address = segments
            .iter()
            .find_map(|p| {
                let delta = off.checked_sub(u32le(p, 4))?;
                (delta + size <= u32le(p, 16) && u32le(p, 8) + delta == u32le(s, 12))
                    .then(|| u32le(p, 12) + delta)
            })
            .ok_or("ELF 段没有对应的加载地址")?;
        ranges.push((address, elf.get(off..off + size).ok_or("ELF 段越界")?));
    }
    if ranges.is_empty() {
        return Err("ELF 无可加载段".into());
    }
    ranges.sort_by_key(|r| r.0);
    Ok(ranges)
}

fn check_hex(text: &str, sections: &[(usize, &[u8])]) -> Result<()> {
    let mut base = 0;
    let mut index = 0;
    let mut offset = 0;
    let mut eof = false;
    for line in text.lines() {
        if eof
            || !line.starts_with(':')
            || !line.is_ascii()
            || line.len() < 11
            || line.len() > 521
            || line.len() % 2 != 1
        {
            return Err("HEX 记录格式异常".into());
        }
        let bytes = (1..line.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&line[i..i + 2], 16).map_err(err))
            .collect::<Result<Vec<_>>>()?;
        if bytes[0] as usize + 5 != bytes.len()
            || bytes.iter().copied().fold(0u8, u8::wrapping_add) != 0
        {
            return Err("HEX 长度或校验和错误".into());
        }
        let addr = u16::from_be_bytes([bytes[1], bytes[2]]) as usize;
        let payload = &bytes[4..bytes.len() - 1];
        match (bytes[3], addr, payload) {
            (0, _, data) if !data.is_empty() => {
                for (n, b) in data.iter().enumerate() {
                    let Some((expected, section)) = sections.get(index) else {
                        return Err("HEX 包含额外数据".into());
                    };
                    if base + addr + n != expected + offset || *b != section[offset] {
                        return Err("HEX 地址或数据与 ELF 不一致".into());
                    }
                    offset += 1;
                    if offset == section.len() {
                        index += 1;
                        offset = 0;
                    }
                }
            }
            (1, 0, []) => eof = true,
            (kind @ (2 | 4), 0, [a, b]) => {
                base = (u16::from_be_bytes([*a, *b]) as usize) << if kind == 2 { 4 } else { 16 }
            }
            (3 | 5, 0, [_, _, _, _]) => {}
            _ => return Err("不支持的 HEX 记录".into()),
        }
    }
    if !eof || index != sections.len() || index == 0 {
        return Err("HEX 为空、缺少结束记录或内容不完整".into());
    }
    Ok(())
}

pub fn verify(elf: &[u8], hex: &[u8]) -> Result<()> {
    let sections = load_sections(elf)?;
    check_hex(std::str::from_utf8(hex).map_err(err)?, &sections)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn require_matching_address_data_checksum_and_eof() {
        let ranges = [(0x08000000, &[1u8, 2][..])];
        let good = ":020000040800F2\n:020000000102FB\n:00000001FF\n";
        assert!(check_hex(good, &ranges).is_ok());
        for bad in [
            "".into(),
            good.replace("FB", "FF"),
            good.replace("0102", "0201"),
            good.replace("0800F2", "0900F1"),
            good.replace(":00000001FF", ""),
        ] {
            assert!(check_hex(&bad, &ranges).is_err());
        }
    }
}
