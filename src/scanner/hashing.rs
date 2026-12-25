//! SHA-256 hashing utilities.
//!
//! Used by the scanner to compute the integrity hash of every file.

use crate::error::{Result, SentinelError};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Supported hash algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HashAlgorithm {
    #[default]
    Sha256,
}

impl HashAlgorithm {
    pub fn name(&self) -> &'static str {
        match self {
            HashAlgorithm::Sha256 => "SHA-256",
        }
    }
}

/// Hash the contents of a file and return the lowercase hex digest.
pub fn hash_file(path: &Path, algorithm: HashAlgorithm) -> Result<String> {
    match algorithm {
        HashAlgorithm::Sha256 => {
            let mut file = File::open(path)
                .map_err(|e| SentinelError::io(format!("opening {path:?} for hashing"), e))?;
            let mut hasher = Sha256::new();
            let mut buffer = [0u8; 64 * 1024];
            loop {
                let n = file
                    .read(&mut buffer)
                    .map_err(|e| SentinelError::io(format!("reading {path:?}"), e))?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
            }
            let digest = hasher.finalize();
            Ok(format_digest(&digest))
        }
    }
}

/// Hash an in-memory buffer and return the lowercase hex digest.
pub fn hash_bytes(data: &[u8], algorithm: HashAlgorithm) -> String {
    match algorithm {
        HashAlgorithm::Sha256 => {
            let mut hasher = Sha256::new();
            hasher.update(data);
            format_digest(&hasher.finalize())
        }
    }
}

fn format_digest(digest: &sha2::digest::Output<Sha256>) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_empty_input_matches_sha256_test_vector() {
        let expected = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(
            hash_bytes(&[], HashAlgorithm::Sha256),
            expected
        );
    }

    #[test]
    fn hash_abc_matches_sha256_test_vector() {
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(hash_bytes(b"abc", HashAlgorithm::Sha256), expected);
    }

    #[test]
    fn hash_file_roundtrip_matches_bytes() -> Result<()> {
        let tmp = std::env::temp_dir().join(format!(
            "sentinelfs-hash-file-test-{}.bin",
            std::process::id()
        ));
        std::fs::write(&tmp, b"hello world")
            .map_err(|e| SentinelError::io("writing test file", e))?;
        let digest = hash_file(&tmp, HashAlgorithm::Sha256)?;
        let expected = hash_bytes(b"hello world", HashAlgorithm::Sha256);
        assert_eq!(digest, expected);
        std::fs::remove_file(&tmp).ok();
        Ok(())
    }

    #[test]
    fn hash_invalid_path_returns_error() {
        let result = hash_file(
            std::path::Path::new("/nonexistent/sentinelfs/file.hash"),
            HashAlgorithm::Sha256,
        );
        assert!(result.is_err());
    }
}
