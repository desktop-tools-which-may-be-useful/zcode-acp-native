//! VQL value codec and the 13-byte frame header used by zcode-server's
//! WebSocket RPC. Mirrors `server-core.js` (4.0.0).
//!
//! Tags: 0 undefined, 1 string, 2 bytes, 3 vscode-buffer, 4 array,
//! 5 JSON object, 6 int32. Lengths and ints are little-endian 7-bit varints.

use anyhow::{bail, Result};
use serde_json::{json, Value};

pub const HEADER_SIZE: usize = 13;
pub const FRAME_TYPE_REGULAR: u8 = 1;

fn write_varint(out: &mut Vec<u8>, mut value: u32) {
    if value == 0 {
        out.push(0);
        return;
    }
    while value != 0 {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value > 0 {
            byte |= 0x80;
        }
        out.push(byte);
    }
}

fn read_varint(buf: &[u8], pos: &mut usize) -> Result<u32> {
    let mut value: u32 = 0;
    let mut shift = 0;
    loop {
        let Some(&byte) = buf.get(*pos) else {
            bail!("VQL: truncated varint");
        };
        *pos += 1;
        value |= ((byte & 0x7f) as u32) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
        if shift >= 32 {
            bail!("VQL: varint overflow");
        }
    }
}

pub fn encode(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(&mut out, value);
    out
}

fn encode_into(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Null => {
            out.push(5);
            write_json(out, value);
        }
        Value::Bool(_) => {
            out.push(5);
            write_json(out, value);
        }
        Value::Number(number) => {
            if let Some(int) = number.as_i64() {
                if i32::try_from(int).is_ok() {
                    out.push(6);
                    write_varint(out, int as u32);
                    return;
                }
            }
            out.push(5);
            write_json(out, value);
        }
        Value::String(text) => {
            out.push(1);
            write_varint(out, text.len() as u32);
            out.extend_from_slice(text.as_bytes());
        }
        Value::Array(items) => {
            out.push(4);
            write_varint(out, items.len() as u32);
            for item in items {
                encode_into(out, item);
            }
        }
        Value::Object(_) => {
            out.push(5);
            write_json(out, value);
        }
    }
}

fn write_json(out: &mut Vec<u8>, value: &Value) {
    let text = serde_json::to_vec(value).expect("JSON value");
    write_varint(out, text.len() as u32);
    out.extend_from_slice(&text);
}

pub fn decode_values(buf: &[u8]) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    let mut pos = 0;
    while pos < buf.len() {
        values.push(decode_one(buf, &mut pos)?);
    }
    Ok(values)
}

fn decode_one(buf: &[u8], pos: &mut usize) -> Result<Value> {
    let Some(&tag) = buf.get(*pos) else {
        bail!("VQL: truncated value");
    };
    *pos += 1;
    match tag {
        0 => Ok(Value::Null),
        1 | 2 | 3 | 5 => {
            let len = read_varint(buf, pos)? as usize;
            let end = pos
                .checked_add(len)
                .filter(|end| *end <= buf.len())
                .ok_or_else(|| anyhow::anyhow!("VQL: truncated body"))?;
            let body = &buf[*pos..end];
            *pos = end;
            match tag {
                1 => Ok(Value::String(String::from_utf8_lossy(body).into_owned())),
                2 | 3 => Ok(json!({ "type": "buffer", "len": len })),
                _ => Ok(serde_json::from_slice(body)?),
            }
        }
        4 => {
            let len = read_varint(buf, pos)? as usize;
            let mut items = Vec::with_capacity(len.min(1024));
            for _ in 0..len {
                items.push(decode_one(buf, pos)?);
            }
            Ok(Value::Array(items))
        }
        6 => Ok(json!(read_varint(buf, pos)?)),
        other => bail!("VQL: unknown tag {other}"),
    }
}

pub fn frame(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_SIZE + body.len());
    out.push(FRAME_TYPE_REGULAR);
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(body);
    out
}

pub struct Frame {
    pub body: Vec<u8>,
}

/// Drain complete frames from `buffer`, leaving a partial tail in place.
pub fn drain_frames(buffer: &mut Vec<u8>) -> Vec<Frame> {
    let mut frames = Vec::new();
    loop {
        if buffer.len() < HEADER_SIZE {
            break;
        }
        let len = u32::from_be_bytes([buffer[9], buffer[10], buffer[11], buffer[12]]) as usize;
        let total = HEADER_SIZE + len;
        if buffer.len() < total {
            break;
        }
        let body = buffer[HEADER_SIZE..total].to_vec();
        buffer.drain(..total);
        frames.push(Frame { body });
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_and_ints_match_the_wire() {
        assert_eq!(encode(&json!("hi")), vec![1, 2, 104, 105]);
        assert_eq!(encode(&json!(0)), vec![6, 0]);
        assert_eq!(encode(&json!(300)), vec![6, 0xac, 0x02]);
    }

    #[test]
    fn header_plus_args_round_trip() {
        let body = [
            encode(&json!([100, 7, "zcode-agent", "listSessions"])),
            encode(&json!([{"workspacePath": "/tmp/x"}])),
        ]
        .concat();
        let values = decode_values(&body).unwrap();
        assert_eq!(values[0], json!([100, 7, "zcode-agent", "listSessions"]));
        assert_eq!(values[1], json!([{"workspacePath": "/tmp/x"}]));
    }

    #[test]
    fn partial_frames_stay_buffered() {
        let one = frame(&encode(&json!([204, 2])));
        let mut buffer = one[..one.len() - 1].to_vec();
        assert!(drain_frames(&mut buffer).is_empty());
        buffer.extend_from_slice(&one[one.len() - 1..]);
        let frames = drain_frames(&mut buffer);
        assert_eq!(frames.len(), 1);
        assert_eq!(decode_values(&frames[0].body).unwrap()[0], json!([204, 2]));
    }
}
