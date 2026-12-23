use std::io::{self, Read};

pub const HANDSHAKE: u8 = 22;
pub const APP_DATA: u8 = 23;

pub struct TlsRecord {
    pub ctype: u8,
    pub length: u16,
    pub raw: Vec<u8>,
}

impl TlsRecord {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut hdr = [0u8; 5];
        reader.read_exact(&mut hdr)?;
        let length = u16::from_be_bytes([hdr[3], hdr[4]]);

        let mut raw = Vec::with_capacity(5 + length as usize);
        raw.extend_from_slice(&hdr);
        raw.resize(5 + length as usize, 0);
        reader.read_exact(&mut raw[5..])?;

        Ok(Self {
            ctype: hdr[0],
            length,
            raw,
        })
    }

    pub fn sni(&self) -> Option<String> {
        if self.ctype != HANDSHAKE {
            return None;
        }

        let r = &self.raw;
        let byte = |i: usize| r.get(i).copied();
        let u16_at =
            |i: usize| Some(u16::from_be_bytes([r.get(i).copied()?, r.get(i + 1).copied()?]));

        let mut p = 5usize;
        if byte(p)? != 1 {
            return None;
        }
        p += 4 + 2 + 32;
        p += 1 + byte(p)? as usize;
        let n = u16_at(p)? as usize;
        p += 2 + n;
        p += 1 + byte(p)? as usize;
        let ext_total = u16_at(p)? as usize;
        p += 2;
        let end = (p + ext_total).min(r.len());

        while p + 4 <= end {
            let etype = u16_at(p)?;
            let elen = u16_at(p + 2)? as usize;
            p += 4;
            if etype == 0 {
                let q = p + 2;
                if byte(q)? != 0 {
                    return None;
                }
                let nlen = u16_at(q + 1)? as usize;
                let name = r.get(q + 3..q + 3 + nlen)?;
                return std::str::from_utf8(name)
                    .ok()
                    .map(|s| s.to_lowercase().trim_end_matches('.').to_string());
            }
            p += elen;
        }
        None
    }
}
