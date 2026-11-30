//! Serialized listener lifecycle. Construction requires an existing credential;
//! nothing here provisions an integration or installs a vendor hook.
use crate::{windows, windows_credentials::Integration};
use std::{io, path::PathBuf};
use tokio::{
    net::windows::named_pipe::NamedPipeServer,
    sync::{mpsc, oneshot, watch},
};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Draining,
    Rotating,
    Stopped,
    Failed,
}

enum Action {
    Restart,
    Rotate,
    Revoke,
    Shutdown,
}

struct Request {
    action: Action,
    reply: oneshot::Sender<io::Result<()>>,
}

/// One controller owns one exclusive pipe for its whole lifetime. Requests are
/// serialized even if a caller cancels after enqueueing. Dropping the last owner
/// requests graceful shutdown; call shutdown to wait for the drain explicitly.
pub struct Listener {
    commands: mpsc::Sender<Request>,
    status: watch::Receiver<Status>,
}

impl Listener {
    pub async fn start(
        integration: Integration,
        instance: String,
        journal: PathBuf,
    ) -> io::Result<Self> {
        let root = credential(integration, instance.clone(), false).await?;
        let pipe = windows::bind_local(&instance)?;
        let (commands, receiver) = mpsc::channel(8);
        let (status, observer) = watch::channel(Status::Running);
        tokio::spawn(run(
            integration,
            instance,
            journal,
            pipe,
            root,
            receiver,
            status,
        ));
        Ok(Self {
            commands,
            status: observer,
        })
    }

    pub fn status(&self) -> Status {
        let status = *self.status.borrow();
        if self.status.has_changed().is_err() && status != Status::Stopped {
            Status::Failed
        } else {
            status
        }
    }

    /// Drain the old epoch and reload the selected vault entry.
    pub async fn restart(&self) -> io::Result<()> {
        self.request(Action::Restart).await
    }

    /// Drain, rotate in the vault, then authenticate only with the new root.
    pub async fn rotate(&self) -> io::Result<()> {
        self.request(Action::Rotate).await
    }

    /// Drain, remove the vault entry and release the endpoint. Terminal.
    pub async fn revoke(&self) -> io::Result<()> {
        self.request(Action::Revoke).await
    }

    /// Drain and release the endpoint without deleting its credential. Terminal.
    pub async fn shutdown(&self) -> io::Result<()> {
        self.request(Action::Shutdown).await
    }

    async fn request(&self, action: Action) -> io::Result<()> {
        let (reply, response) = oneshot::channel();
        self.commands
            .send(Request { action, reply })
            .await
            .map_err(|_| stopped())?;
        response.await.map_err(|_| stopped())?
    }
}

fn stopped() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "listener stopped")
}

async fn credential(
    integration: Integration,
    instance: String,
    rotate: bool,
) -> io::Result<Zeroizing<[u8; 32]>> {
    tokio::task::spawn_blocking(move || {
        if rotate {
            integration.rotate(&instance)?;
        }
        integration.load(&instance)
    })
    .await
    .map_err(|_| io::Error::other("credential worker failed"))?
}

async fn run(
    integration: Integration,
    instance: String,
    journal: PathBuf,
    mut pipe: NamedPipeServer,
    mut root: Zeroizing<[u8; 32]>,
    mut commands: mpsc::Receiver<Request>,
    status: watch::Sender<Status>,
) {
    let (agent, source) = integration.identity();
    loop {
        let (stop, shutdown) = oneshot::channel();
        let (request, served) = {
            let serving =
                windows::serve_reserved(&mut pipe, &root, agent, source, &journal, async {
                    let _ = shutdown.await;
                });
            tokio::pin!(serving);
            tokio::select! {
                biased;
                request = commands.recv() => {
                    status.send_replace(Status::Draining);
                    let _ = stop.send(());
                    (request, serving.await)
                }
                _ = &mut serving => {
                    status.send_replace(Status::Failed);
                    return;
                }
            }
        };
        if let Err(error) = served {
            drop(root);
            drop(pipe);
            status.send_replace(Status::Failed);
            if let Some(request) = request {
                let _ = request.reply.send(Err(error));
            }
            return;
        }
        // The authenticated storage worker and receipt have finished. No old
        // root survives a credential mutation, including failed mutations.
        drop(root);
        let Some(request) = request else {
            drop(pipe);
            status.send_replace(Status::Stopped);
            return;
        };
        let result = match request.action {
            Action::Shutdown => Ok(None),
            Action::Revoke => {
                let instance = instance.clone();
                tokio::task::spawn_blocking(move || integration.revoke(&instance))
                    .await
                    .map_err(|_| io::Error::other("credential worker failed"))
                    .and_then(|result| result)
                    .map(|()| None)
            }
            Action::Restart | Action::Rotate => {
                // Disconnect also cancels pending I/O. Keep the same exclusive
                // handle so another process cannot squat during rotation.
                let disconnected = match pipe.disconnect() {
                    Err(error) if error.raw_os_error() != Some(233) => Err(error),
                    _ => Ok(()), // ERROR_PIPE_NOT_CONNECTED is already drained.
                };
                if let Err(error) = disconnected {
                    Err(error)
                } else {
                    status.send_replace(Status::Rotating);
                    credential(
                        integration,
                        instance.clone(),
                        matches!(request.action, Action::Rotate),
                    )
                    .await
                    .map(Some)
                }
            }
        };
        match result {
            Ok(Some(next)) => {
                root = next;
                status.send_replace(Status::Running);
                let _ = request.reply.send(Ok(()));
            }
            terminal => {
                drop(pipe);
                status.send_replace(if terminal.is_ok() {
                    Status::Stopped
                } else {
                    Status::Failed
                });
                let _ = request.reply.send(terminal.map(|_| ()));
                return;
            }
        }
    }
}
