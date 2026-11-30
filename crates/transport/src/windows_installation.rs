//! Explicit, recoverable hook file transactions. No configuration discovery,
//! hook execution, credential changes or desktop activation happens here.
use crate::{keys::nonce, windows_boundary};
use agentbell_adapters::install_plan::{InstallPlan, MAX_CONFIG_BYTES};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Component, Path, PathBuf, Prefix},
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
};

const MAGIC: &[u8; 6] = b"ABHI1\0";
const RECEIPT_BYTES: usize = 103;

#[derive(Debug, PartialEq, Eq)]
pub enum State {
    Original,
    Applied,
    Conflict,
}

/// Immutable snapshots are stored as private sibling files before replacement.
/// Keep the public receipt ID to reopen after an application restart. Contents
/// deliberately implement neither Debug nor Serialize.
pub struct Transaction {
    path: PathBuf,
    id: String,
}

struct Receipt {
    before: Option<[u8; 32]>,
    after: [u8; 32],
    target: [u8; 32],
}

impl Transaction {
    /// Prepare only; the caller must present the plan and explicitly commit.
    pub fn prepare(path: &Path, plan: &InstallPlan) -> io::Result<Self> {
        let path = checked_path(path)?;
        let _lock = lock(&path)?;
        let current = snapshot(&path, MAX_CONFIG_BYTES)?;
        plan.apply_to(current.as_deref()).map_err(|_| conflict())?;
        if !plan.changes() {
            return Err(invalid("configuration already installed"));
        }
        let id = nonce()?[..16].iter().map(|b| format!("{b:02x}")).collect();
        let transaction = Self { path, id };
        let receipt = Receipt {
            before: plan.original().map(digest),
            after: digest(plan.preview()),
            target: target_digest(&transaction.path)?,
        };
        let mut created = Vec::new();
        let result = (|| {
            if let Some(before) = plan.original() {
                let path = transaction.artifact("before");
                create_blob(&path, before)?;
                created.push(path);
            }
            let after = transaction.artifact("after");
            create_blob(&after, plan.preview())?;
            created.push(after);
            let manifest = transaction.artifact("receipt");
            create_blob(&manifest, &receipt.encode())?;
            Ok(())
        })();
        if let Err(error) = result {
            for path in created {
                let _ = fs::remove_file(path);
            }
            return Err(error);
        }
        Ok(transaction)
    }

    /// Reopen only a receipt for this exact local configuration path.
    pub fn open(path: &Path, id: &str) -> io::Result<Self> {
        if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid("invalid receipt identifier"));
        }
        let transaction = Self {
            path: checked_path(path)?,
            id: id.to_ascii_lowercase(),
        };
        let _lock = lock(&transaction.path)?;
        transaction.receipt()?;
        Ok(transaction)
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn state(&self) -> io::Result<State> {
        let _lock = lock(&self.path)?;
        let receipt = self.receipt()?;
        Ok(receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()))
    }

    /// Compare under the AgentBell writer lock, then replace on the same volume.
    /// Independent editors must be closed; Windows provides no file-content CAS
    /// spanning arbitrary third-party renames between comparison and replacement.
    pub fn commit(&self) -> io::Result<()> {
        let _lock = lock(&self.path)?;
        let receipt = self.receipt()?;
        match receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) {
            State::Applied => return Ok(()),
            State::Conflict => return Err(conflict()),
            State::Original => {}
        }
        let after = self.verified_blob("after", receipt.after)?;
        let staged = self.stage("apply-stage", &after)?;
        // Recheck after potentially slow staging I/O.
        if receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) != State::Original {
            return Err(conflict());
        }
        windows_boundary::replace_file(&self.path, &staged, receipt.before.is_some())?;
        if receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) != State::Applied {
            return Err(conflict());
        }
        Ok(())
    }

    /// Restore exact original bytes, or restore absence by moving our new file
    /// to a retained recovery artifact. Any later configuration edit blocks undo.
    pub fn rollback(&self) -> io::Result<()> {
        let _lock = lock(&self.path)?;
        let receipt = self.receipt()?;
        match receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) {
            State::Original => return Ok(()),
            State::Conflict => return Err(conflict()),
            State::Applied => {}
        }
        if let Some(before) = receipt.before {
            let original = self.verified_blob("before", before)?;
            let staged = self.stage("rollback-stage", &original)?;
            if receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) != State::Applied {
                return Err(conflict());
            }
            windows_boundary::replace_file(&self.path, &staged, true)?;
        } else {
            let removed = self.artifact("removed");
            let previous = snapshot(&removed, MAX_CONFIG_BYTES)?;
            if previous
                .as_deref()
                .is_some_and(|bytes| digest(bytes) != receipt.after)
            {
                return Err(conflict());
            }
            if receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) != State::Applied {
                return Err(conflict());
            }
            windows_boundary::replace_file(&removed, &self.path, previous.is_some())?;
        }
        if receipt.state(snapshot(&self.path, MAX_CONFIG_BYTES)?.as_deref()) != State::Original {
            return Err(conflict());
        }
        Ok(())
    }

    fn artifact(&self, suffix: &str) -> PathBuf {
        self.path
            .with_file_name(format!("hooks.json.agentbell-{}.{}", self.id, suffix))
    }

    fn receipt(&self) -> io::Result<Receipt> {
        checked_path(&self.path)?;
        let bytes = snapshot(&self.artifact("receipt"), RECEIPT_BYTES)?
            .ok_or_else(|| invalid("installation receipt missing"))?;
        let receipt = Receipt::decode(&bytes)?;
        if receipt.target != target_digest(&self.path)? {
            return Err(invalid("receipt target mismatch"));
        }
        self.verified_blob("after", receipt.after)?;
        if let Some(before) = receipt.before {
            self.verified_blob("before", before)?;
        }
        Ok(receipt)
    }

    fn verified_blob(&self, suffix: &str, expected: [u8; 32]) -> io::Result<Vec<u8>> {
        let bytes = snapshot(&self.artifact(suffix), MAX_CONFIG_BYTES)?
            .ok_or_else(|| invalid("installation snapshot missing"))?;
        if digest(&bytes) != expected {
            return Err(invalid("installation snapshot changed"));
        }
        Ok(bytes)
    }

    fn stage(&self, suffix: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.artifact(suffix);
        match snapshot(&path, MAX_CONFIG_BYTES)? {
            Some(existing) if existing == bytes => {
                // A recovered stage may have inherited or externally changed
                // permissions. Recreate it privately before moving it into place.
                // Immutable before/after snapshots remain the recovery source.
                fs::remove_file(&path)?;
                create_blob(&path, bytes)?;
            }
            Some(_) => return Err(conflict()),
            None => create_blob(&path, bytes)?,
        }
        Ok(path)
    }
}

impl Receipt {
    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(RECEIPT_BYTES);
        bytes.extend_from_slice(MAGIC);
        bytes.push(u8::from(self.before.is_some()));
        bytes.extend_from_slice(&self.before.unwrap_or([0; 32]));
        bytes.extend_from_slice(&self.after);
        bytes.extend_from_slice(&self.target);
        bytes
    }

    fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() != RECEIPT_BYTES || &bytes[..6] != MAGIC || bytes[6] > 1 {
            return Err(invalid("invalid installation receipt"));
        }
        let before: [u8; 32] = bytes[7..39].try_into().expect("checked receipt length");
        if bytes[6] == 0 && before != [0; 32] {
            return Err(invalid("invalid original state"));
        }
        Ok(Self {
            before: (bytes[6] == 1).then_some(before),
            after: bytes[39..71].try_into().expect("checked receipt length"),
            target: bytes[71..103].try_into().expect("checked receipt length"),
        })
    }

    fn state(&self, bytes: Option<&[u8]>) -> State {
        let current = bytes.map(digest);
        if current == self.before {
            State::Original
        } else if current == Some(self.after) {
            State::Applied
        } else {
            State::Conflict
        }
    }
}

fn checked_path(path: &Path) -> io::Result<PathBuf> {
    if !path.is_absolute()
        || path.file_name().and_then(|name| name.to_str()) != Some("hooks.json")
        || !matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
    {
        return Err(invalid("expected a local absolute hooks.json path"));
    }
    let mut partial = PathBuf::new();
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err(invalid("parent traversal is unsupported"));
        }
        partial.push(component);
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        match fs::symlink_metadata(&partial) {
            Ok(metadata) => {
                if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                    return Err(invalid("reparse points are unsupported"));
                }
                if partial == path && !metadata.is_file() {
                    return Err(invalid("configuration is not a file"));
                }
                if partial != path && !metadata.is_dir() {
                    return Err(invalid("invalid configuration directory"));
                }
            }
            Err(error) if partial == path && error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(fs::canonicalize(
        path.parent()
            .ok_or_else(|| invalid("missing parent directory"))?,
    )?
    .join("hooks.json"))
}

fn lock(path: &Path) -> io::Result<File> {
    checked_path(path)?;
    let file =
        windows_boundary::private_file(&path.with_file_name("hooks.json.agentbell.lock"), true)?;
    regular(&file)?;
    Ok(file)
}

fn regular(file: &File) -> io::Result<()> {
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(invalid("expected an ordinary file"));
    }
    Ok(())
}

fn snapshot(path: &Path, limit: usize) -> io::Result<Option<Vec<u8>>> {
    let file = match OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    regular(&file)?;
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(invalid("installation file too large"));
    }
    Ok(Some(bytes))
}

fn create_blob(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = windows_boundary::private_file(path, false)?;
    let result = regular(&file)
        .and_then(|()| file.write_all(bytes))
        .and_then(|()| file.sync_all());
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn target_digest(path: &Path) -> io::Result<[u8; 32]> {
    Ok(digest(
        path.to_str()
            .ok_or_else(|| invalid("unsupported file name"))?
            .to_lowercase()
            .as_bytes(),
    ))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn conflict() -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        "configuration changed; create a fresh preview",
    )
}
