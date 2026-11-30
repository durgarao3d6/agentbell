use crate::{keys, windows, windows_boundary};
use agentbell_domain::event::{Agent, Source};
use std::{future::Future, io, path::Path};
use zeroize::Zeroizing;

#[derive(Clone, Copy)]
pub enum Integration {
    CodexCli,
    AntigravityCli,
    AntigravityDesktop,
}

impl Integration {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "codex-cli" => Some(Self::CodexCli),
            "antigravity-cli" => Some(Self::AntigravityCli),
            "antigravity-desktop" => Some(Self::AntigravityDesktop),
            _ => None,
        }
    }

    fn target(self, instance: &str) -> io::Result<Vec<u16>> {
        windows::pipe_path(instance)?;
        let name = match self {
            Self::CodexCli => "codex-cli",
            Self::AntigravityCli => "antigravity-cli",
            Self::AntigravityDesktop => "antigravity-desktop",
        };
        Ok(format!(
            "AgentBell/credentials/v1/{name}/{}",
            instance.to_ascii_lowercase()
        )
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect())
    }

    pub(crate) fn identity(self) -> (Agent, Source) {
        match self {
            Self::CodexCli => (Agent::Codex, Source::Cli),
            Self::AntigravityCli => (Agent::Antigravity, Source::Cli),
            Self::AntigravityDesktop => (Agent::Antigravity, Source::Desktop),
        }
    }

    /// Create or replace one credential. Stop its listener before rotating.
    pub fn rotate(self, instance: &str) -> io::Result<()> {
        let target = self.target(instance)?;
        let root = Zeroizing::new(keys::nonce()?);
        let protected = windows_boundary::protect_root(&root)?;
        windows_boundary::write_credential(&target, &protected)
    }

    pub fn load(self, instance: &str) -> io::Result<Zeroizing<[u8; 32]>> {
        windows_boundary::read_credential(&self.target(instance)?)
    }

    /// Remove the vault entry. Stop its listener first to clear the active root.
    pub fn revoke(self, instance: &str) -> io::Result<()> {
        windows_boundary::delete_credential(&self.target(instance)?)
    }

    /// Fail before binding if the installation credential is unavailable.
    pub async fn serve(
        self,
        instance: &str,
        journal: &Path,
        shutdown: impl Future<Output = ()>,
    ) -> io::Result<()> {
        let owned_instance = instance.to_owned();
        let root = tokio::task::spawn_blocking(move || self.load(&owned_instance))
            .await
            .map_err(|_| io::Error::other("credential worker failed"))??;
        let (agent, source) = self.identity();
        windows::serve_local(
            windows::bind_local(instance)?,
            &root,
            agent,
            source,
            journal,
            shutdown,
        )
        .await
    }
}
