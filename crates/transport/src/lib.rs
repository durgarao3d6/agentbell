//! Bounded stream framing and authenticated Windows pipe primitives.
//! Desktop activation remains gated on live integration acceptance.
use std::io::{self, Read, Write};

pub const MAX_FRAME: usize = agentbell_protocol::MAX_BODY + 45;
pub const MIN_FRAME: usize = 45;

fn checked_length(length: usize) -> io::Result<usize> {
    if !(MIN_FRAME..=MAX_FRAME).contains(&length) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid frame length",
        ));
    }
    Ok(length)
}

pub fn read_frame(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut prefix = [0; 4];
    reader.read_exact(&mut prefix)?;
    let length = checked_length(u32::from_be_bytes(prefix) as usize)?;
    let mut frame = vec![0; length];
    reader.read_exact(&mut frame)?;
    Ok(frame)
}

pub fn write_frame(writer: &mut impl Write, frame: &[u8]) -> io::Result<()> {
    let length = checked_length(frame.len())?;
    writer.write_all(&(length as u32).to_be_bytes())?;
    writer.write_all(frame)
}

pub mod async_connection;
pub mod client;
pub mod connection;
pub mod handshake;
pub mod keys;

#[cfg(windows)]
pub mod windows;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_boundary;
#[cfg(windows)]
pub mod windows_credentials;
#[cfg(windows)]
pub mod windows_installation;
#[cfg(windows)]
pub mod windows_lifecycle;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let frame = agentbell_protocol::Channel::new([1; 32])
            .encode(1, b"test")
            .unwrap();
        let mut bytes = Vec::new();
        write_frame(&mut bytes, &frame).unwrap();
        assert_eq!(read_frame(&mut bytes.as_slice()).unwrap(), frame);
    }
    #[test]
    fn rejects_invalid_length_before_body_read() {
        for length in [0, 44, u32::MAX] {
            assert_eq!(
                read_frame(&mut length.to_be_bytes().as_slice())
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
    #[test]
    fn rejects_truncated_frame() {
        assert_eq!(
            read_frame(&mut 45u32.to_be_bytes().as_slice())
                .unwrap_err()
                .kind(),
            io::ErrorKind::UnexpectedEof
        );
    }
}
