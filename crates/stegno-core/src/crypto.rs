//! Encryption of the content (optional, only when a password is given).
//!
//! AES and Argon2 come from the crates `aes-gcm` and `argon2` and are never
//! implemented by hand. The parameters are defined in `SPEC.md`, section 6.
//!
//! Sources: NIST FIPS 197 (AES), BSI TR-02102-1 (GCM, Argon2id, IV and tag length).

use crate::Result;

/// The two keys derived from one password.
///
/// Has no `Debug` on purpose, so the keys cannot end up in a log by accident.
pub struct Keys {
    /// Key for AES-256-GCM.
    pub encryption: [u8; 32],
    /// Seed for the scatter pattern.
    pub scatter: [u8; 32],
}

/// Returns `N` random bytes from the operating system.
pub fn random_bytes<const N: usize>() -> Result<[u8; N]> {
    todo!()
}

/// Derives both keys from the password with Argon2id. Slow on purpose, so
/// guessing passwords is expensive: call it in a background thread.
pub fn derive_keys(_password: &str, _salt: &[u8; 16]) -> Result<Keys> {
    todo!()
}

/// Encrypts with AES-256-GCM. `aad` is not encrypted, but protected against
/// changes. The result is 16 bytes longer than `plain`.
pub fn encrypt(_key: &[u8; 32], _nonce: &[u8; 12], _plain: &[u8], _aad: &[u8]) -> Result<Vec<u8>> {
    todo!()
}

/// Reverses [`encrypt`]. Fails if the key is wrong or anything was changed.
pub fn decrypt(_key: &[u8; 32], _nonce: &[u8; 12], _cipher: &[u8], _aad: &[u8]) -> Result<Vec<u8>> {
    todo!()
}
