//! Encryption of the message (optional, only when a password is given).
//!
//! Sources: NIST FIPS 197 (AES), BSI TR-02102-1 (GCM, Argon2id, IV and tag length).
//! Use the crates `aes-gcm` and `argon2`, do not implement AES yourself.
//!
//! TODO:
//! - Derive 64 bytes from password + random 16-byte salt with Argon2id:
//!   bytes 0..32 = AES-256 key, bytes 32..64 = seed for the permutation.
//! - Choose Argon2 parameters so it takes below ~1 s on a normal laptop,
//!   measure and justify them in a comment.
//! - Encrypt with AES-256-GCM: random 96-bit nonce, 128-bit tag.
//! - Decrypting with a wrong password must return a `StegnoError`, not garbage.
