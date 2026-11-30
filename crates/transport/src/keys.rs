//! Connection key derivation. The root must be provisioned through an
//! authenticated OS boundary; this module does not establish peer identity.
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::io;
use zeroize::Zeroizing;

pub type Nonce = [u8; 32];

pub fn nonce() -> io::Result<Nonce> {
    let mut bytes = [0; 32];
    getrandom::getrandom(&mut bytes).map_err(|_| io::Error::other("OS randomness unavailable"))?;
    Ok(bytes)
}

pub struct DirectionalKeys {
    pub request: Zeroizing<[u8; 32]>,
    pub response: Zeroizing<[u8; 32]>,
}

fn derive(
    root: &[u8; 32],
    client: &Nonce,
    server: &Nonce,
    direction: &[u8],
) -> Zeroizing<[u8; 32]> {
    let mut mac = Hmac::<Sha256>::new_from_slice(root).expect("HMAC accepts 32-byte keys");
    mac.update(b"AgentBell/connection-keys/v1\0");
    mac.update(client);
    mac.update(server);
    mac.update(direction);
    Zeroizing::new(mac.finalize().into_bytes().into())
}

/// Both peers must authenticate the transcript and use fresh OS nonces.
/// Root credentials must be unique to the authorized integration identity.
pub fn connection_keys(
    root: &[u8; 32],
    client: &Nonce,
    server: &Nonce,
) -> io::Result<DirectionalKeys> {
    if client == server || *client == [0; 32] || *server == [0; 32] || *root == [0; 32] {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid key material",
        ));
    }
    Ok(DirectionalKeys {
        request: derive(root, client, server, b"request"),
        response: derive(root, client, server, b"response"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_directional_and_transcript_bound() {
        let a = connection_keys(&[1; 32], &[2; 32], &[3; 32]).unwrap();
        let b = connection_keys(&[1; 32], &[2; 32], &[3; 32]).unwrap();
        assert_eq!(*a.request, *b.request);
        assert_ne!(*a.request, *a.response);
        assert_ne!(
            *a.request,
            *connection_keys(&[1; 32], &[2; 32], &[4; 32])
                .unwrap()
                .request
        );
        assert_ne!(
            *a.request,
            *connection_keys(&[4; 32], &[2; 32], &[3; 32])
                .unwrap()
                .request
        );
        assert_ne!(
            *a.request,
            *connection_keys(&[1; 32], &[3; 32], &[2; 32])
                .unwrap()
                .request
        );
    }
    #[test]
    fn rejects_invalid_material() {
        assert!(connection_keys(&[0; 32], &[2; 32], &[3; 32]).is_err());
        assert!(connection_keys(&[1; 32], &[0; 32], &[3; 32]).is_err());
        assert!(connection_keys(&[1; 32], &[2; 32], &[2; 32]).is_err());
    }
}
