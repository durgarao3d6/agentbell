//! Authenticated request and response codec. OS peer authorization and fresh
//! directional key provisioning remain prerequisites for real pipe traffic.
use agentbell_protocol::Channel;
use std::io;

#[derive(Debug, PartialEq, Eq)]
pub enum Receipt {
    Recorded,
    Duplicate,
    Ignored,
    Rejected,
    Unavailable,
}

pub struct PendingReply(Channel);

/// Build one request and a single-use response verifier.
pub fn prepare(
    request_key: [u8; 32],
    response_key: [u8; 32],
    body: &[u8],
) -> io::Result<(Vec<u8>, PendingReply)> {
    if request_key == response_key {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "directional keys must differ",
        ));
    }
    let frame = Channel::new(request_key)
        .encode(1, body)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid request"))?;
    Ok((frame, PendingReply(Channel::new(response_key))))
}

impl PendingReply {
    /// Consume the verifier even if authentication fails.
    pub fn verify(mut self, frame: &[u8]) -> io::Result<Receipt> {
        let body = self.0.decode(frame).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid response authentication",
            )
        })?;
        match body {
            b"recorded" => Ok(Receipt::Recorded),
            b"duplicate" => Ok(Receipt::Duplicate),
            b"ignored" => Ok(Receipt::Ignored),
            b"rejected" => Ok(Receipt::Rejected),
            b"unavailable" => Ok(Receipt::Unavailable),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unknown receipt",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verifies_known_receipts() {
        for (body, expected) in [
            (b"recorded".as_slice(), Receipt::Recorded),
            (b"duplicate".as_slice(), Receipt::Duplicate),
            (b"ignored".as_slice(), Receipt::Ignored),
            (b"rejected".as_slice(), Receipt::Rejected),
            (b"unavailable".as_slice(), Receipt::Unavailable),
        ] {
            let (request, pending) = prepare([1; 32], [2; 32], b"request").unwrap();
            assert_eq!(Channel::new([1; 32]).decode(&request).unwrap(), b"request");
            assert_eq!(
                pending
                    .verify(&Channel::new([2; 32]).encode(1, body).unwrap())
                    .unwrap(),
                expected
            );
        }
    }
    #[test]
    fn rejects_forgery_unknown_receipt_and_wrong_sequence() {
        for (key, seq, body) in [
            ([1; 32], 1, b"recorded".as_slice()),
            ([2; 32], 1, b"success".as_slice()),
            ([2; 32], 2, b"recorded".as_slice()),
        ] {
            let (_, pending) = prepare([1; 32], [2; 32], b"request").unwrap();
            assert!(pending
                .verify(&Channel::new(key).encode(seq, body).unwrap())
                .is_err());
        }
        assert!(prepare([1; 32], [1; 32], b"request").is_err());
    }
}
