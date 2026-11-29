//! Client-side local pipe I/O. The listener must authorize the OS peer before
//! accepting the handshake. Callers supply the selected integration root.
use crate::{async_connection, client::Receipt};
use std::io;
use tokio::net::windows::named_pipe::ClientOptions;

/// Authenticate the server before sending one event over a fresh local pipe.
pub async fn exchange(instance: &str, root: &[u8; 32], body: &[u8]) -> io::Result<Receipt> {
    if instance.len() != 32 || !instance.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid instance"));
    }
    if body.len() > agentbell_protocol::MAX_BODY {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid request"));
    }
    let path = format!(r"\\.\pipe\AgentBell-{}", instance);
    let pipe = ClientOptions::new()
        .security_qos_flags(0x0010_0000) // SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS
        .open(path)?;
    async_connection::exchange(pipe, root, body).await
}
