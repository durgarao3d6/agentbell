//! Authenticated framing primitives; no socket or key provisioning.
use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

type Auth = Hmac<Sha256>;
pub const MAX_BODY: usize = 256 * 1024;
const HEADER: usize = 13;
const TAG: usize = 32;
const CONTEXT: &[u8] = b"AgentBell/hook-ingress/v1\0";

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Size,
    Version,
    Authentication,
    Sequence,
}

/// Dedicated per-connection key, provisioned by an authenticated transport.
/// Never reuse a key across connections or directions.
pub struct Channel {
    key: Zeroizing<[u8; 32]>,
    last: u64,
}

impl Channel {
    pub fn new(key: [u8; 32]) -> Self {
        Self {
            key: Zeroizing::new(key),
            last: 0,
        }
    }

    fn mac(&self) -> Auth {
        let mut mac = Auth::new_from_slice(self.key.as_ref()).expect("HMAC accepts 32-byte keys");
        mac.update(CONTEXT);
        mac
    }

    /// Sender supplies strictly increasing sequence starting at one.
    pub fn encode(&self, sequence: u64, body: &[u8]) -> Result<Vec<u8>, Error> {
        if body.len() > MAX_BODY {
            return Err(Error::Size);
        }
        if sequence == 0 {
            return Err(Error::Sequence);
        }
        let mut frame = Vec::with_capacity(HEADER + body.len() + TAG);
        frame.push(1);
        frame.extend_from_slice(&sequence.to_be_bytes());
        frame.extend_from_slice(&(body.len() as u32).to_be_bytes());
        frame.extend_from_slice(body);
        let mut mac = self.mac();
        mac.update(&frame);
        frame.extend_from_slice(&mac.finalize().into_bytes());
        Ok(frame)
    }

    /// Authenticate before accepting sequence or exposing body.
    pub fn decode<'a>(&mut self, frame: &'a [u8]) -> Result<&'a [u8], Error> {
        if frame.len() < HEADER + TAG || frame.len() > HEADER + MAX_BODY + TAG {
            return Err(Error::Size);
        }
        let split = frame.len() - TAG;
        let mut mac = self.mac();
        mac.update(&frame[..split]);
        mac.verify_slice(&frame[split..])
            .map_err(|_| Error::Authentication)?;
        if frame[0] != 1 {
            return Err(Error::Version);
        }
        let sequence = u64::from_be_bytes(frame[1..9].try_into().map_err(|_| Error::Size)?);
        let size = u32::from_be_bytes(frame[9..13].try_into().map_err(|_| Error::Size)?) as usize;
        if size != split - HEADER {
            return Err(Error::Size);
        }
        if self.last.checked_add(1) != Some(sequence) {
            return Err(Error::Sequence);
        }
        self.last = sequence;
        Ok(&frame[HEADER..split])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticates_and_rejects_replay() {
        let sender = Channel::new([1; 32]);
        let mut receiver = Channel::new([1; 32]);
        let frame = sender.encode(1, b"event").unwrap();
        assert_eq!(receiver.decode(&frame), Ok(b"event".as_slice()));
        assert_eq!(receiver.decode(&frame), Err(Error::Sequence));
        assert_eq!(
            receiver.decode(&sender.encode(2, b"next").unwrap()),
            Ok(b"next".as_slice())
        );
    }
    #[test]
    fn rejects_tampering_and_wrong_key_without_advancing() {
        let sender = Channel::new([1; 32]);
        let mut receiver = Channel::new([1; 32]);
        let original = sender.encode(1, b"event").unwrap();
        let mut altered = original.clone();
        altered[HEADER] ^= 1;
        assert_eq!(receiver.decode(&altered), Err(Error::Authentication));
        assert_eq!(
            Channel::new([2; 32]).decode(&original),
            Err(Error::Authentication)
        );
        assert!(receiver.decode(&original).is_ok());
    }
    #[test]
    fn rejects_gaps_and_size_violations() {
        let sender = Channel::new([1; 32]);
        let mut receiver = Channel::new([1; 32]);
        assert_eq!(
            receiver.decode(&sender.encode(2, b"event").unwrap()),
            Err(Error::Sequence)
        );
        assert_eq!(receiver.decode(b"short"), Err(Error::Size));
        assert_eq!(sender.encode(1, &vec![0; MAX_BODY + 1]), Err(Error::Size));
    }
}
