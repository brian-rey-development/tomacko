use bytes::{Buf, BytesMut};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;

use crate::{Opcode, ProtocolError};

const MAX_FRAME_BYTES: usize = 1024 * 1024;
const MAX_LENGTH_DIGITS: usize = 7;

/// A received message whose payload has not been interpreted yet.
#[derive(Debug)]
pub struct Frame {
    pub opcode: Opcode,
    payload: Box<RawValue>,
}

impl Frame {
    pub fn parse<T: DeserializeOwned>(&self) -> Result<T, ProtocolError> {
        Ok(serde_json::from_str(self.payload.get())?)
    }
}

/// Encodes a message as `<length>[opcode, payload]`, with the length in bytes.
pub fn encode(opcode: Opcode, payload: &impl Serialize) -> Result<Vec<u8>, ProtocolError> {
    let json = serde_json::to_vec(&(opcode, payload))?;
    let mut frame = json.len().to_string().into_bytes();
    frame.extend_from_slice(&json);
    Ok(frame)
}

/// Takes the first complete frame out of `buffer`, or returns `None` and leaves
/// the buffer untouched when more bytes are needed.
pub fn decode(buffer: &mut BytesMut) -> Result<Option<Frame>, ProtocolError> {
    let Some(prefix_len) = buffer.iter().position(|byte| *byte == b'[') else {
        return if buffer.len() > MAX_LENGTH_DIGITS {
            Err(ProtocolError::InvalidLength)
        } else {
            Ok(None)
        };
    };
    let json_len = parse_length(&buffer[..prefix_len])?;
    if json_len > MAX_FRAME_BYTES {
        return Err(ProtocolError::FrameTooLarge(json_len));
    }
    if buffer.len() < prefix_len + json_len {
        return Ok(None);
    }
    buffer.advance(prefix_len);
    let (opcode, payload) = serde_json::from_slice(&buffer.split_to(json_len))?;
    Ok(Some(Frame { opcode, payload }))
}

fn parse_length(digits: &[u8]) -> Result<usize, ProtocolError> {
    std::str::from_utf8(digits)
        .ok()
        .and_then(|digits| digits.parse().ok())
        .ok_or(ProtocolError::InvalidLength)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn length_counts_bytes_and_not_characters() {
        let frame = encode(Opcode::OK, &json!({"title": "Ñandú"})).unwrap();

        assert_eq!(frame, "23[0,{\"title\":\"Ñandú\"}]".as_bytes());
    }

    #[test]
    fn decodes_consecutive_frames_split_at_any_byte() {
        let mut wire = encode(Opcode::OK, &json!({"a": 1})).unwrap();
        wire.extend(encode(Opcode::NOOP, &json!({})).unwrap());

        let mut buffer = BytesMut::new();
        let mut opcodes = Vec::new();
        for byte in wire {
            buffer.extend_from_slice(&[byte]);
            opcodes.extend(decode(&mut buffer).unwrap().map(|frame| frame.opcode));
        }

        assert_eq!(opcodes, [Opcode::OK, Opcode::NOOP]);
        assert!(buffer.is_empty());
    }

    #[test]
    fn payload_is_parsed_on_demand() {
        let mut buffer = BytesMut::from(&encode(Opcode::OK, &json!({"a": 1})).unwrap()[..]);

        let frame = decode(&mut buffer).unwrap().unwrap();

        assert_eq!(frame.parse::<Value>().unwrap(), json!({"a": 1}));
    }

    #[test]
    fn rejects_streams_that_are_not_the_protocol() {
        let decode_all = |bytes: &[u8]| decode(&mut BytesMut::from(bytes));

        assert!(matches!(
            decode_all(b"GET / HTTP/1.1"),
            Err(ProtocolError::InvalidLength)
        ));
        assert!(matches!(
            decode_all(b"abc[0,{}]"),
            Err(ProtocolError::InvalidLength)
        ));
        assert!(matches!(
            decode_all(b"9999999[0"),
            Err(ProtocolError::FrameTooLarge(9_999_999))
        ));
    }
}
