//! Author keys (D175): every author signs their own shows, so a console or Studio can tell
//! who made a change and that nobody altered it after.
//!
//! The owner chose a key per author. The private key stays on the console or in Studio
//! (`author.key` in the data folder, readable by this user only); a USB stick carries only a
//! backup sealed with the author's PIN (Argon2id, then XChaCha20-Poly1305), to bring the key
//! to another console or computer. Signatures are Ed25519. Everything here works offline.

use std::path::Path;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

const FILE: &str = "author.key";
/// The file name of a backup on a stick.
pub const BACKUP: &str = "author-key.zkey";
/// A PIN has at least this many digits.
pub const PIN_DIGITS: usize = 6;
/// Argon2id cost of a backup: 64 MiB and 3 passes make every PIN guess slow.
const MEMORY_KIB: u32 = 64 * 1024;
const PASSES: u32 = 3;

/// An author's own key: the name they sign with and the private key.
pub struct AuthorKey {
    /// Who signs, as shown in a show's history.
    pub name: String,
    secret: SigningKey,
}

impl std::fmt::Debug for AuthorKey {
    /// Never prints the private key.
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "AuthorKey({}, {})", self.name, self.public())
    }
}

/// What `author.key` holds.
#[derive(Serialize, Deserialize)]
struct Stored {
    name: String,
    secret: String,
}

/// A backup as it is written on a stick: the key sealed with the PIN.
#[derive(Serialize, Deserialize)]
struct Sealed {
    /// Format, for later changes.
    v: u32,
    name: String,
    public: String,
    /// Argon2id memory in KiB and passes.
    m: u32,
    t: u32,
    salt: String,
    nonce: String,
    sealed: String,
}

impl AuthorKey {
    /// The public key, as 64 hex digits; shown next to the author's name.
    #[must_use]
    pub fn public(&self) -> String {
        hex(self.secret.verifying_key().as_bytes())
    }

    /// Signs `data`: 128 hex digits.
    #[must_use]
    pub fn sign(&self, data: &[u8]) -> String {
        hex(&self.secret.sign(data).to_bytes())
    }

    /// A backup for a USB stick, sealed with `pin`.
    ///
    /// # Errors
    /// The PIN is too short, or no random numbers were to be had.
    pub fn backup(&self, pin: &str) -> Result<String, String> {
        self.backup_with(pin, MEMORY_KIB, PASSES)
    }

    fn backup_with(&self, pin: &str, memory: u32, passes: u32) -> Result<String, String> {
        pin_ok(pin)?;
        let salt: [u8; 16] = random()?;
        let nonce: [u8; 24] = random()?;
        let key = stretch(pin, &salt, memory, passes)?;
        let sealed = XChaCha20Poly1305::new(Key::from_slice(&key))
            .encrypt(
                XNonce::from_slice(&nonce),
                self.secret.to_bytes().as_slice(),
            )
            .map_err(|_| "the backup could not be sealed".to_owned())?;
        serde_json::to_string_pretty(&Sealed {
            v: 1,
            name: self.name.clone(),
            public: self.public(),
            m: memory,
            t: passes,
            salt: hex(&salt),
            nonce: hex(&nonce),
            sealed: hex(&sealed),
        })
        .map_err(|error| error.to_string())
    }
}

/// This author's key on this console or computer, if one was made or restored.
#[must_use]
pub fn mine(data: &Path) -> Option<AuthorKey> {
    let text = std::fs::read_to_string(data.join(FILE)).ok()?;
    let stored: Stored = serde_json::from_str(&text).ok()?;
    let secret: [u8; 32] = unhex(&stored.secret)?.try_into().ok()?;
    Some(AuthorKey {
        name: stored.name,
        secret: SigningKey::from_bytes(&secret),
    })
}

/// Makes a new key for `name` and keeps it in `data`. An existing key is never replaced.
///
/// # Errors
/// There is already a key, the name is empty, or the file could not be written.
pub fn make(data: &Path, name: &str) -> Result<AuthorKey, String> {
    if mine(data).is_some() {
        return Err("this computer already has an author key".to_owned());
    }
    let key = AuthorKey {
        name: clean_name(name)?,
        secret: SigningKey::from_bytes(&random()?),
    };
    keep(data, &key)?;
    Ok(key)
}

/// Brings a key from a stick's backup to this console or computer.
///
/// # Errors
/// The PIN is wrong, the backup is damaged, or there is already another key here.
pub fn restore(data: &Path, backup: &str, pin: &str) -> Result<AuthorKey, String> {
    let key = open(backup, pin)?;
    if let Some(here) = mine(data) {
        if here.public() == key.public() {
            return Ok(here);
        }
        return Err("this computer already has another author key".to_owned());
    }
    keep(data, &key)?;
    Ok(key)
}

/// Whether `signature` is `public`'s signature of `data`.
#[must_use]
pub fn check(public: &str, data: &[u8], signature: &str) -> bool {
    let Some(public) = unhex(public).and_then(|bytes| <[u8; 32]>::try_from(bytes).ok()) else {
        return false;
    };
    let Some(signature) = unhex(signature).and_then(|bytes| <[u8; 64]>::try_from(bytes).ok())
    else {
        return false;
    };
    VerifyingKey::from_bytes(&public).is_ok_and(|public| {
        public
            .verify(data, &Signature::from_bytes(&signature))
            .is_ok()
    })
}

/// Opens a backup with its PIN.
fn open(backup: &str, pin: &str) -> Result<AuthorKey, String> {
    let damaged = || "this is not a Zcenery key backup, or it is damaged".to_owned();
    let sealed: Sealed = serde_json::from_str(backup).map_err(|_| damaged())?;
    // Bounds keep a crafted backup from asking for gigabytes of memory.
    if sealed.v != 1 || !(8..=1024 * 1024).contains(&sealed.m) || !(1..=10).contains(&sealed.t) {
        return Err(damaged());
    }
    let salt = unhex(&sealed.salt).ok_or_else(damaged)?;
    let nonce = unhex(&sealed.nonce).ok_or_else(damaged)?;
    let data = unhex(&sealed.sealed).ok_or_else(damaged)?;
    if nonce.len() != 24 || salt.len() < 8 {
        return Err(damaged());
    }
    let key = stretch(pin, &salt, sealed.m, sealed.t)?;
    let secret = XChaCha20Poly1305::new(Key::from_slice(&key))
        .decrypt(XNonce::from_slice(&nonce), data.as_slice())
        .map_err(|_| "wrong PIN".to_owned())?;
    let secret: [u8; 32] = secret.try_into().map_err(|_| damaged())?;
    let key = AuthorKey {
        name: clean_name(&sealed.name)?,
        secret: SigningKey::from_bytes(&secret),
    };
    if key.public() != sealed.public {
        return Err(damaged());
    }
    Ok(key)
}

fn pin_ok(pin: &str) -> Result<(), String> {
    if pin.len() >= PIN_DIGITS && pin.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(())
    } else {
        Err(format!("a PIN of at least {PIN_DIGITS} digits"))
    }
}

fn clean_name(name: &str) -> Result<String, String> {
    let name: String = name
        .chars()
        .filter(|letter| !letter.is_control())
        .take(40)
        .collect();
    let name = name.trim();
    if name.is_empty() {
        Err("a name to sign with".to_owned())
    } else {
        Ok(name.to_owned())
    }
}

/// A 32-byte key from the PIN: Argon2id makes each guess cost `memory` KiB and time.
fn stretch(pin: &str, salt: &[u8], memory: u32, passes: u32) -> Result<[u8; 32], String> {
    let params = Params::new(memory, passes, 1, Some(32)).map_err(|error| error.to_string())?;
    let mut out = [0; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pin.as_bytes(), salt, &mut out)
        .map_err(|error| error.to_string())?;
    Ok(out)
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    getrandom::getrandom(&mut bytes).map_err(|error| error.to_string())?;
    Ok(bytes)
}

fn keep(data: &Path, key: &AuthorKey) -> Result<(), String> {
    let text = serde_json::to_string(&Stored {
        name: key.name.clone(),
        secret: hex(&key.secret.to_bytes()),
    })
    .map_err(|error| error.to_string())?;
    crate::online::profile::write_private(data, FILE, &text)
}

/// Writes bytes as lowercase hex, two letters per byte.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
#[path = "../../tests/stick/keys.rs"]
mod tests;
