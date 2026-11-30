//! Local pipe I/O. Callers supply an installation-selected root and identity.
use crate::{
    async_connection, client::Receipt, handshake, keys::DirectionalKeys, windows_boundary,
};
use agentbell_domain::event::{Agent, Source};
use agentbell_persistence::Store;
use std::{future::Future, io, path::Path, time::Duration};
use tokio::io::AsyncReadExt;
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeServer};

pub(crate) fn pipe_path(instance: &str) -> io::Result<String> {
    if instance.len() != 32 || !instance.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid instance",
        ));
    }
    Ok(format!(r"\\.\pipe\AgentBell-{}", instance))
}

/// Bind one local instance for the current Windows user. The caller must complete
/// OS peer verification and credential authentication before ingesting an event.
pub fn bind_local(instance: &str) -> io::Result<NamedPipeServer> {
    windows_boundary::bind(&pipe_path(instance)?)
}

/// Authenticate the server before sending one event over a fresh local pipe.
pub async fn exchange(instance: &str, root: &[u8; 32], body: &[u8]) -> io::Result<Receipt> {
    if body.len() > agentbell_protocol::MAX_BODY {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid request",
        ));
    }
    let path = pipe_path(instance)?;
    let pipe = ClientOptions::new()
        .security_qos_flags(0x0011_0000) // SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION
        .open(path)?;
    async_connection::exchange(pipe, root, body).await
}

/// Complete OS peer authorization and mutual authentication before reading any event.
pub async fn authenticate_peer(
    pipe: &mut NamedPipeServer,
    root: &[u8; 32],
) -> io::Result<DirectionalKeys> {
    handshake::server_checked(pipe, root, windows_boundary::authorize_peer).await
}

/// Wait for one connection and authenticate it, or drop the endpoint on shutdown.
pub async fn accept_authenticated(
    mut pipe: NamedPipeServer,
    root: &[u8; 32],
    shutdown: impl Future<Output = ()>,
) -> io::Result<Option<(NamedPipeServer, DirectionalKeys)>> {
    let authenticate = async {
        pipe.connect().await?;
        authenticate_peer(&mut pipe, root).await
    };
    let keys = tokio::select! {
        biased;
        () = shutdown => return Ok(None),
        result = authenticate => result?,
    };
    Ok(Some((pipe, keys)))
}

/// Serve one event per connection on a single exclusively bound pipe.
pub async fn serve_local(
    mut pipe: NamedPipeServer,
    root: &[u8; 32],
    agent: Agent,
    source: Source,
    journal: &Path,
    shutdown: impl Future<Output = ()>,
) -> io::Result<()> {
    serve_reserved(&mut pipe, root, agent, source, journal, shutdown).await
}

/// Retain exclusive ownership across credential changes. The caller disconnects
/// any interrupted unauthenticated peer before starting another serving epoch.
pub(crate) async fn serve_reserved(
    pipe: &mut NamedPipeServer,
    root: &[u8; 32],
    agent: Agent,
    source: Source,
    journal: &Path,
    shutdown: impl Future<Output = ()>,
) -> io::Result<()> {
    if *root == [0; 32] {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid root"));
    }
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            biased;
            () = &mut shutdown => return Ok(()),
            result = pipe.connect() => result?,
        }
        let keys = tokio::select! {
            biased;
            () = &mut shutdown => return Ok(()),
            result = authenticate_peer(pipe, root) => result,
        };
        if let Ok(keys) = keys {
            let connection = crate::connection::AuthorizedConnection::new(
                *keys.request,
                *keys.response,
                agent,
                source,
            )?;
            let path = journal.to_path_buf();
            let store = tokio::task::spawn_blocking(move || Store::open(&path))
                .await
                .map_err(|_| io::Error::other("journal worker failed"))?
                .map_err(|_| io::Error::other("journal unavailable"))?;
            if async_connection::serve(&mut *pipe, connection, store)
                .await
                .is_ok()
            {
                // Let the client consume the receipt before disconnect discards pipe buffers.
                let mut byte = [0];
                let _ =
                    tokio::time::timeout(Duration::from_millis(250), pipe.read(&mut byte)).await;
            }
        }
        pipe.disconnect()?;
    }
}

/// Wrap a root with user-scoped DPAPI for protected credential storage.
pub fn protect_root(root: &[u8; 32]) -> io::Result<Vec<u8>> {
    windows_boundary::protect_root(root)
}

/// Unwrap a root in the current Windows user context.
pub fn unprotect_root(protected: &[u8]) -> io::Result<zeroize::Zeroizing<[u8; 32]>> {
    windows_boundary::unprotect_root(protected)
}

/// Read a bounded DPAPI blob from a trusted local installation path.
/// The provisioning caller must set and validate the installation ACL.
pub fn load_protected_root(path: &std::path::Path) -> io::Result<zeroize::Zeroizing<[u8; 32]>> {
    use std::io::Read;
    use std::path::{Component, Prefix};

    if !path.is_absolute()
        || !matches!(path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        )
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "credential path must be drive-absolute",
        ));
    }
    let mut blob = Vec::new();
    let file = std::fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "credential must be a file",
        ));
    }
    file.take(4097).read_to_end(&mut blob)?;
    unprotect_root(&blob)
}
