//! One request per authenticated connection. The caller must provision fresh
//! directional keys and authorize the peer before invoking this module.
use crate::{read_frame, write_frame};
use agentbell_application::{Handler, Reply};
use agentbell_domain::event::{Agent, Source};
use agentbell_persistence::Store;
use agentbell_protocol::Channel;
use std::io::{self, Read, Write};

pub struct AuthorizedConnection {
    request: Handler,
    response: Channel,
}

impl AuthorizedConnection {
    /// Keys must be independently provisioned for this connection.
    pub fn new(
        request_key: [u8; 32],
        response_key: [u8; 32],
        agent: Agent,
        source: Source,
    ) -> io::Result<Self> {
        if request_key == response_key {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "directional keys must differ",
            ));
        }
        Ok(Self {
            request: Handler::new(Channel::new(request_key), agent, source),
            response: Channel::new(response_key),
        })
    }

    /// Consume the connection state so it cannot serve another request.
    /// Caller owns stream deadlines and peer authorization.
    pub fn serve(mut self, stream: &mut (impl Read + Write), store: &mut Store) -> io::Result<()> {
        let frame = read_frame(stream)?;
        let response = self.respond(&frame, store)?;
        write_frame(stream, &response)?;
        stream.flush()
    }

    pub(crate) fn respond(&mut self, frame: &[u8], store: &mut Store) -> io::Result<Vec<u8>> {
        let reply = self.request.handle(frame, store);
        let body: &[u8] = match reply {
            Reply::Recorded => b"recorded",
            Reply::Duplicate => b"duplicate",
            Reply::Ignored => b"ignored",
            Reply::Rejected => b"rejected",
            Reply::Unavailable => b"unavailable",
        };
        self.response
            .encode(1, body)
            .map_err(|_| io::Error::other("response encoding failed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::path::Path;

    struct Duplex {
        input: Cursor<Vec<u8>>,
        output: Vec<u8>,
    }
    impl Read for Duplex {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.input.read(buf)
        }
    }
    impl Write for Duplex {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.output.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn records_and_authenticates_reply() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let body = br#"{"delivery_id":"e1","hook":"Stop","payload":"{\"session_id\":\"s1\",\"hook_event_name\":\"Stop\"}"}"#;
        let frame = Channel::new([1; 32]).encode(1, body).unwrap();
        let mut input = Vec::new();
        write_frame(&mut input, &frame).unwrap();
        let mut stream = Duplex {
            input: Cursor::new(input),
            output: Vec::new(),
        };
        AuthorizedConnection::new([1; 32], [2; 32], Agent::Codex, Source::Cli)
            .unwrap()
            .serve(&mut stream, &mut store)
            .unwrap();
        let reply = read_frame(&mut stream.output.as_slice()).unwrap();
        assert_eq!(
            Channel::new([2; 32]).decode(&reply),
            Ok(b"recorded".as_slice())
        );
        assert!(Channel::new([1; 32]).decode(&reply).is_err());
        assert_eq!(store.sessions().unwrap().len(), 1);
    }

    #[test]
    fn rejects_equal_keys_and_wrong_request_key() {
        assert!(AuthorizedConnection::new([1; 32], [1; 32], Agent::Codex, Source::Cli).is_err());
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let mut input = Vec::new();
        write_frame(
            &mut input,
            &Channel::new([3; 32]).encode(1, b"invalid").unwrap(),
        )
        .unwrap();
        let mut stream = Duplex {
            input: Cursor::new(input),
            output: Vec::new(),
        };
        AuthorizedConnection::new([1; 32], [2; 32], Agent::Codex, Source::Cli)
            .unwrap()
            .serve(&mut stream, &mut store)
            .unwrap();
        let reply = read_frame(&mut stream.output.as_slice()).unwrap();
        assert_eq!(
            Channel::new([2; 32]).decode(&reply),
            Ok(b"rejected".as_slice())
        );
        assert!(store.sessions().unwrap().is_empty());
    }
}
