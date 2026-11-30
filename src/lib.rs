//! RFC 4648 base32 codec with explicit padding control.
//! The public functions keep I/O out of the codec so callers can decide how
//! to move binary payloads between files, pipes, or storage adapters.

use crate::error::B32Error;

pub mod error;

const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Encodes bytes as uppercase base32.
pub fn encode(input: &[u8], padding: bool, lowercase: bool) -> String {
    let mut out = String::with_capacity((input.len() * 8 + 4) / 5 + 7);
    let mut buffer: u64 = 0;
    let mut bits: u32 = 0;

    for &byte in input {
        buffer = (buffer << 8) | u64::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let index = ((buffer >> bits) & 0x1f) as usize;
            out.push(ALPHABET[index] as char);
        }
    }

    if bits > 0 {
        let index = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(ALPHABET[index] as char);
    }

    if padding {
        while out.len() % 8 != 0 {
            out.push('=');
        }
    }
    if lowercase {
        out.make_ascii_lowercase();
    }
    out
}

/// Decodes base32 text, accepting either alphabet case.
pub fn decode(input: &str) -> Result<Vec<u8>, B32Error> {
    let bytes = input.as_bytes();
    let mut values = Vec::with_capacity(bytes.len());
    let mut pad_start = None;

    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'=' {
            if pad_start.is_none() {
                pad_start = Some(index);
            }
            continue;
        }
        if pad_start.is_some() {
            return Err(B32Error::InvalidPadding { index });
        }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a',
            b'2'..=b'7' => byte - b'2' + 26,
            _ => return Err(B32Error::InvalidSymbol { byte, index }),
        };
        values.push(value);
    }

    let pad_count = pad_start.map_or(0, |start| bytes.len() - start);
    if pad_count > 0 {
        if bytes.len() % 8 != 0 || !matches!(pad_count, 1 | 3 | 4 | 6) {
            return Err(B32Error::InvalidPadding {
                index: pad_start.unwrap_or(0),
            });
        }
    }

    let remainder = values.len() % 8;
    if !matches!(remainder, 0 | 2 | 4 | 5 | 7) {
        return Err(B32Error::InvalidLength {
            length: values.len(),
        });
    }
    if pad_count > 0 && remainder + pad_count != 8 {
        return Err(B32Error::InvalidPadding {
            index: pad_start.unwrap_or(0),
        });
    }

    let mut out = Vec::with_capacity(values.len() * 5 / 8);
    let mut buffer: u64 = 0;
    let mut bits: u32 = 0;
    for value in values {
        buffer = (buffer << 5) | u64::from(value);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    if bits > 0 {
        let mask = (1u64 << bits) - 1;
        if buffer & mask != 0 {
            return Err(B32Error::NonZeroTrailingBits { bits });
        }
    }
    Ok(out)
}
