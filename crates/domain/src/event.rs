//! Validated identifiers and typed event metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Agent {
    Antigravity,
    Codex,
    Claude,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Desktop,
    Cli,
    VsCode,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidId;

impl Id {
    pub fn parse(value: &str) -> Result<Self, InvalidId> {
        let bytes = value.as_bytes();
        if bytes.is_empty()
            || bytes.len() > 128
            || !bytes[0].is_ascii_alphanumeric()
            || !bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(b))
        {
            return Err(InvalidId);
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SessionKey {
    pub agent: Agent,
    pub source: Source,
    pub id: Id,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Discovered,
    TurnStarted,
    TurnFinished,
    InputRequested,
    ErrorReported,
    Ended,
}

/// Sequence is assigned by a trusted ingestion layer, not by an external hook.
/// A production receiver must persist ordering and deduplication transactionally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub key: SessionKey,
    pub id: Id,
    pub sequence: u64,
    pub kind: EventKind,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_ids() {
        assert!(Id::parse("abc-123").is_ok());
        for bad in ["", "../secret", "a/b", "a\n", "é"] {
            assert!(Id::parse(bad).is_err());
        }
        assert!(Id::parse(&"a".repeat(129)).is_err());
    }
}
