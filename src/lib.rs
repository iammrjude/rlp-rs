//! Minimal RLP implementation

#[derive(Debug, PartialEq)]
pub enum Rlp {
    Bytes(Vec<u8>),
    List(Vec<Rlp>),
}

pub fn encode(input: &Rlp) -> Vec<u8> {
    match input {
        Rlp::Bytes(bytes) => encode_bytes(bytes),
        Rlp::List(list) => encode_list(list),
    }
}

fn encode_bytes(bytes: &[u8]) -> Vec<u8> {
    let len = bytes.len();

    if len == 1 && bytes[0] <= 0x7f {
        return vec![bytes[0]];
    }

    if len <= 55 {
        let mut out = vec![0x80 + len as u8];
        out.extend_from_slice(bytes);
        out
    } else {
        let len_bytes = to_be_bytes(len);
        let mut out = vec![0xb7 + len_bytes.len() as u8];
        out.extend(len_bytes);
        out.extend_from_slice(bytes);
        out
    }
}

fn encode_list(list: &[Rlp]) -> Vec<u8> {
    let payload: Vec<u8> = list.iter().flat_map(|item| encode(item)).collect();
    let len = payload.len();

    if len <= 55 {
        let mut out = vec![0xc0 + len as u8];
        out.extend(payload);
        out
    } else {
        let len_bytes = to_be_bytes(len);
        let mut out = vec![0xf7 + len_bytes.len() as u8];
        out.extend(len_bytes);
        out.extend(payload);
        out
    }
}

fn to_be_bytes(len: usize) -> Vec<u8> {
    let mut buf = vec![];
    let mut n = len;

    while n > 0 {
        buf.push((n & 0xff) as u8);
        n >>= 8;
    }

    buf.reverse();
    buf
}

pub fn decode(input: &[u8]) -> Result<(Rlp, usize), String> {
    if input.is_empty() {
        return Err("Empty input".into());
    }

    let prefix = input[0];

    match prefix {
        0x00..=0x7f => Ok((Rlp::Bytes(vec![prefix]), 1)),

        0x80..=0xb7 => {
            let len = (prefix - 0x80) as usize;
            let start = 1;
            let end = start + len;
            if input.len() < end {
                return Err("Input too short".into());
            }
            Ok((Rlp::Bytes(input[start..end].to_vec()), end))
        }

        0xb8..=0xbf => {
            let len_of_len = (prefix - 0xb7) as usize;
            let start = 1;
            let end = start + len_of_len;

            if input.len() < end {
                return Err("Invalid length".into());
            }

            let len = from_be_bytes(&input[start..end]);
            let data_start = end;
            let data_end = data_start + len;

            if input.len() < data_end {
                return Err("Input too short".into());
            }

            Ok((Rlp::Bytes(input[data_start..data_end].to_vec()), data_end))
        }

        _ => Err("Decoding for lists not implemented".into()),
    }
}

fn from_be_bytes(bytes: &[u8]) -> usize {
    let mut result = 0usize;
    for &b in bytes {
        result = (result << 8) | b as usize;
    }
    result
}
