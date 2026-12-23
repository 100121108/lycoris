use std::net::Ipv4Addr;

pub struct Question {
    pub name: String,
    pub qtype: u16,
    pub end: usize,
}

pub fn parse_question(packet: &[u8]) -> Option<Question> {
    if packet.len() < 12 || u16::from_be_bytes([packet[4], packet[5]]) < 1 {
        return None;
    }

    let mut pos = 12usize;
    let mut labels = Vec::new();

    loop {
        let len = *packet.get(pos)? as usize;
        if len == 0 {
            pos += 1;
            break;
        }
        if len & 0xC0 != 0 {
            return None;
        }

        let label = packet.get(pos + 1..pos + 1 + len)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        pos += 1 + len;
    }

    let qtype = u16::from_be_bytes([*packet.get(pos)?, *packet.get(pos + 1)?]);

    Some(Question {
        name: labels.join("."),
        qtype,
        end: pos + 4,
    })
}

pub fn build_redirect_reply(query: &[u8], q_end: usize, self_ip: Ipv4Addr) -> Vec<u8> {
    let rd = query[2] & 0x01;
    let question = &query[12..q_end];

    let mut out = Vec::with_capacity(query.len() + 16);
    out.extend_from_slice(&query[0..2]);
    out.push(0x80 | 0x04 | rd);
    out.push(0x80);
    out.extend_from_slice(&[0, 1, 0, 1, 0, 0, 0, 0]);
    out.extend_from_slice(question);
    out.extend_from_slice(&0xC00Cu16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&30u32.to_be_bytes());
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&self_ip.octets());
    out
}
