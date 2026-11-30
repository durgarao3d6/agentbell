//! Verification primitives. No production trust root or approved model is shipped.
use ed25519_dalek::{Signature, VerifyingKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};

const MAX_MANIFEST: usize = 4096;
const MAX_MODEL: usize = 64 * 1024 * 1024;
const CONTEXT: &[u8] = b"AgentBell/model-manifest/v1\0";

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Size,
    Signature,
    Manifest,
    Policy,
    Integrity,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u32,
    model: String,
    revision: String,
    release: u64,
    bytes: usize,
    sha256: String,
}

/// The caller must obtain the key and minimum release from trusted application
/// configuration, not from the model host. This verifies bytes, not model safety.
pub fn verify(
    key: &VerifyingKey,
    minimum_release: u64,
    manifest: &[u8],
    signature: &[u8; 64],
    model: &[u8],
) -> Result<(), Error> {
    if manifest.len() > MAX_MANIFEST || model.is_empty() || model.len() > MAX_MODEL {
        return Err(Error::Size);
    }
    let mut message = Vec::with_capacity(CONTEXT.len() + manifest.len());
    message.extend_from_slice(CONTEXT);
    message.extend_from_slice(manifest);
    key.verify_strict(&message, &Signature::from_bytes(signature))
        .map_err(|_| Error::Signature)?;
    let m: Manifest = serde_json::from_slice(manifest).map_err(|_| Error::Manifest)?;
    if m.schema != 1
        || m.model != "mithi-tiny-onnx"
        || m.release == 0
        || m.release < minimum_release
        || m.revision.len() != 40
        || !m.revision.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(Error::Policy);
    }
    if m.bytes != model.len() {
        return Err(Error::Integrity);
    }
    let actual = format!("{:x}", Sha256::digest(model));
    if m.sha256 != actual {
        return Err(Error::Integrity);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn fixture(release: u64) -> (SigningKey, Vec<u8>, [u8; 64]) {
        let key = SigningKey::from_bytes(&[7; 32]);
        let manifest = serde_json::to_vec(&serde_json::json!({
            "schema":1,"model":"mithi-tiny-onnx","revision":"0123456789012345678901234567890123456789",
            "release":release,"bytes":4,"sha256":format!("{:x}",Sha256::digest(b"test"))
        })).unwrap();
        let mut message = CONTEXT.to_vec();
        message.extend_from_slice(&manifest);
        let signature = key.sign(&message).to_bytes();
        (key, manifest, signature)
    }

    #[test]
    fn verifies_exact_bytes_and_rejects_tampering() {
        let (key, manifest, signature) = fixture(2);
        assert_eq!(
            verify(&key.verifying_key(), 2, &manifest, &signature, b"test"),
            Ok(())
        );
        assert_eq!(
            verify(&key.verifying_key(), 2, &manifest, &signature, b"evil"),
            Err(Error::Integrity)
        );
        assert_eq!(
            verify(&key.verifying_key(), 3, &manifest, &signature, b"test"),
            Err(Error::Policy)
        );
        assert_eq!(
            verify(
                &SigningKey::from_bytes(&[8; 32]).verifying_key(),
                2,
                &manifest,
                &signature,
                b"test"
            ),
            Err(Error::Signature)
        );
        let mut changed = manifest.clone();
        changed.push(b' ');
        assert_eq!(
            verify(&key.verifying_key(), 2, &changed, &signature, b"test"),
            Err(Error::Signature)
        );
    }
}
