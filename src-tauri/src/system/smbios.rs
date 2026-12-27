//! Names of the motherboard and the memory modules, from the tables the BIOS
//! gives to Windows (SMBIOS 3, DSP0134).

use serde::Serialize;
use windows::Win32::System::SystemInformation::{GetSystemFirmwareTable, RSMB};

/// Windows puts its own header before the tables.
const WINDOWS_HEADER: usize = 8;
const BIOS: u8 = 0;
const BASEBOARD: u8 = 2;
const MEMORY_DEVICE: u8 = 17;
const END: u8 = 127;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub motherboard: Option<String>,
    pub bios: Option<String>,
    /// One entry for each kind of module.
    pub memory: Vec<Modules>,
}

/// Memory modules of the same kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Modules {
    pub name: Option<String>,
    pub count: u32,
    pub megabytes_each: u32,
    /// Such as "DDR5".
    pub kind: Option<&'static str>,
    /// Transfers per second in millions, as it runs now.
    pub speed: Option<u16>,
}

pub fn read() -> Hardware {
    // SAFETY: Windows writes at most the size of the buffer.
    let data = unsafe {
        let size = GetSystemFirmwareTable(RSMB, 0, None);
        let mut data = vec![0; size as usize];
        let written = GetSystemFirmwareTable(RSMB, 0, Some(&mut data));
        data.truncate(written as usize);
        data
    };
    parse(data.get(WINDOWS_HEADER..).unwrap_or_default())
}

struct Table<'a> {
    kind: u8,
    /// Including the header of four bytes.
    data: &'a [u8],
    strings: Vec<String>,
}

impl Table<'_> {
    fn number(&self, offset: usize) -> Option<u16> {
        let bytes = self.data.get(offset..offset + 2)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// `None` also for the placeholders some BIOSes have.
    fn text(&self, offset: usize) -> Option<String> {
        const PLACEHOLDERS: [&str; 5] = [
            "unknown",
            "default string",
            "to be filled by o.e.m.",
            "not specified",
            "undefined",
        ];
        let number = usize::from(*self.data.get(offset)?);
        let text = self.strings.get(number.checked_sub(1)?)?.trim();
        let is_real = !text.is_empty() && !PLACEHOLDERS.contains(&&*text.to_lowercase());
        is_real.then(|| text.to_owned())
    }
}

/// Splits off the first table.
fn next(data: &[u8]) -> Option<(Table<'_>, &[u8])> {
    let (kind, length) = (*data.first()?, usize::from(*data.get(1)?));
    if length < 4 {
        return None;
    }
    let (table, mut rest) = data.split_at_checked(length)?;
    let mut strings = vec![];
    loop {
        let end = rest.iter().position(|byte| *byte == 0)?;
        let text = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        if text.is_empty() {
            break;
        }
        strings.push(text);
    }
    if strings.is_empty() {
        rest = rest.get(1..)?; // Without strings there are still two zeros.
    }
    let table = Table {
        kind,
        data: table,
        strings,
    };
    Some((table, rest))
}

fn parse(mut data: &[u8]) -> Hardware {
    let mut hardware = Hardware::default();
    while let Some((table, rest)) = next(data) {
        data = rest;
        match table.kind {
            BIOS => hardware.bios = table.text(5),
            BASEBOARD if hardware.motherboard.is_none() => {
                hardware.motherboard = join(table.text(4).map(short), table.text(5));
            }
            MEMORY_DEVICE => {
                let Some(modules) = module(&table) else {
                    continue; // An empty slot.
                };
                let same = hardware.memory.iter_mut().find(|m| {
                    let count = m.count;
                    **m == Modules {
                        count,
                        ..modules.clone()
                    }
                });
                match same {
                    Some(same) => same.count += 1,
                    None => hardware.memory.push(modules),
                }
            }
            END => break,
            _ => {}
        }
    }
    hardware
}

fn module(table: &Table) -> Option<Modules> {
    let megabytes = match table.number(0x0c)? {
        0 | 0xffff => return None,
        0x7fff => {
            let high = u32::from(table.number(0x1e)?) << 16;
            high | u32::from(table.number(0x1c)?)
        }
        kilobytes if kilobytes & 0x8000 != 0 => u32::from(kilobytes & 0x7fff) / 1024,
        megabytes => megabytes.into(),
    };
    let part = table.text(0x1a);
    // Some BIOSes do not know this maker. Its part numbers are distinctive.
    let is_gskill = |part: &String| part.starts_with("F5-") || part.starts_with("F4-");
    let maker = match table.text(0x17) {
        None if part.as_ref().is_some_and(is_gskill) => Some("G.Skill".into()),
        maker => maker,
    };
    let speed = [0x20, 0x15].map(|offset| table.number(offset));
    Some(Modules {
        name: join(maker, part),
        count: 1,
        megabytes_each: megabytes,
        kind: match table.data.get(0x12)? {
            0x18 => Some("DDR3"),
            0x1a => Some("DDR4"),
            0x1e => Some("LPDDR4"),
            0x22 => Some("DDR5"),
            0x23 => Some("LPDDR5"),
            _ => None,
        },
        speed: speed
            .into_iter()
            .flatten()
            .find(|s| ![0, 0xffff].contains(s)),
    })
}

fn short(maker: String) -> String {
    if maker.starts_with("Micro-Star") {
        "MSI".into()
    } else {
        maker
    }
}

fn join(maker: Option<String>, name: Option<String>) -> Option<String> {
    match (maker, name) {
        (Some(maker), Some(name)) => Some(format!("{maker} {name}")),
        (maker, name) => name.or(maker),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(kind: u8, content: &[u8], strings: &[&str]) -> Vec<u8> {
        let mut data = vec![kind, content.len() as u8 + 4, 0, 0];
        data.extend(content);
        for text in strings {
            data.extend(text.as_bytes());
            data.push(0);
        }
        data.extend(if strings.is_empty() {
            &[0, 0][..]
        } else {
            &[0]
        });
        data
    }

    fn memory(megabytes: u16) -> Vec<u8> {
        let mut content = [0; 0x1e];
        content[8..10].copy_from_slice(&megabytes.to_le_bytes());
        content[0x0e] = 0x22;
        content[0x13] = 1;
        content[0x16] = 2;
        content[0x1c..].copy_from_slice(&6400u16.to_le_bytes());
        table(17, &content, &["Unknown", "F5-6000J3636F16G   "])
    }

    #[test]
    fn reads_names() {
        let maker = "Micro-Star International Co., Ltd.";
        let data = [
            table(0, &[1, 2], &["AMI", "1.A41"]),
            table(9, &[7; 5], &[]),
            table(2, &[1, 2], &[maker, "PRO B850M-A WIFI PZ (MS-7E78)"]),
            memory(0),
            memory(16384),
            memory(16384),
            table(127, &[], &[]),
        ]
        .concat();
        let hardware = parse(&data);
        assert_eq!(hardware.bios.as_deref(), Some("1.A41"));
        let board = "MSI PRO B850M-A WIFI PZ (MS-7E78)";
        assert_eq!(hardware.motherboard.as_deref(), Some(board));
        let modules = Modules {
            name: Some("G.Skill F5-6000J3636F16G".into()),
            count: 2,
            megabytes_each: 16384,
            kind: Some("DDR5"),
            speed: Some(6400),
        };
        assert_eq!(hardware.memory, [modules]);
        // Damaged tables must not panic.
        for end in 0..data.len() {
            parse(&data[..end]);
        }
    }
}
