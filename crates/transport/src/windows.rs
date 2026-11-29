//! Client-side local pipe I/O only. Server authentication is a prerequisite
//! for calling this function with real credentials or private data.
use std::{io, time::Duration};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::windows::named_pipe::ClientOptions, time::timeout};
use super::checked_length;

/// Only the fixed local pipe namespace is accepted; no remote UNC paths.
pub async fn exchange(instance: &str, frame: &[u8]) -> io::Result<Vec<u8>> {
    let length = checked_length(frame.len())?;
    if instance.len() != 32 || !instance.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid instance"));
    }
    let path = format!(r"\\.\pipe\AgentBell-{}", instance);
    timeout(Duration::from_secs(3), async {
        let mut pipe = ClientOptions::new()
            .security_qos_flags(0x0010_0000) // SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS
            .open(path)?;
        pipe.write_all(&(length as u32).to_be_bytes()).await?;
        pipe.write_all(frame).await?;
        let mut prefix = [0;4];
        pipe.read_exact(&mut prefix).await?;
        let size = checked_length(u32::from_be_bytes(prefix) as usize)?;
        let mut response = vec![0;size];
        pipe.read_exact(&mut response).await?;
        Ok(response)
    }).await.map_err(|_| io::Error::new(io::ErrorKind::TimedOut,"pipe exchange timed out"))?
}
