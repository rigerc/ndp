//! Secret storage in the OS keychain.
//!
//! Uses the Secret Service on Linux (GNOME Keyring, KWallet), the Keychain on
//! macOS and the Credential Manager on Windows, all through `keyring` 4.

use crate::{Error, Result};

/// The keychain service name every Segue secret is filed under.
pub const SERVICE: &str = "segue";

/// A small key to secret map backed by the OS keychain.
///
/// Keys are free-form (for example `"grant:account-1"`); each becomes the
/// user name of a keychain entry under the `segue` service.
#[derive(Debug, Clone)]
pub struct KeyringStore {
    service: String,
}

impl Default for KeyringStore {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyringStore {
    /// A store under the `segue` service.
    pub fn new() -> Self {
        Self::with_service(SERVICE)
    }

    /// A store under a custom service name (used by tests).
    pub fn with_service(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    fn entry(&self, key: &str) -> Result<keyring::Entry> {
        Ok(keyring::Entry::new(&self.service, key)?)
    }

    /// Reads the secret for `key`; `Ok(None)` when none is stored.
    pub fn get(&self, key: &str) -> Result<Option<String>> {
        absent_is_none(self.entry(key)?.get_password())
    }

    /// Stores `value` under `key`, replacing any earlier secret.
    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        Ok(self.entry(key)?.set_password(value)?)
    }

    /// Removes the secret for `key`. Deleting a missing secret succeeds.
    pub fn delete(&self, key: &str) -> Result<()> {
        match self.entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::Keyring(e)),
        }
    }
}

/// Maps "no entry" to `None`; every other error is kept.
fn absent_is_none(r: keyring::Result<String>) -> Result<Option<String>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(Error::Keyring(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_entry_is_none() {
        assert!(matches!(
            absent_is_none(Err(keyring::Error::NoEntry)),
            Ok(None)
        ));
    }

    #[test]
    fn value_is_some() {
        assert_eq!(absent_is_none(Ok("s".into())).ok(), Some(Some("s".into())));
    }

    #[test]
    fn other_errors_are_kept() {
        let e = absent_is_none(Err(keyring::Error::NoDefaultStore));
        assert!(matches!(
            e,
            Err(Error::Keyring(keyring::Error::NoDefaultStore))
        ));
    }

    /// Needs a running Secret Service (or the OS keychain); run with
    /// `cargo test -p ndp-platform -- --ignored`.
    #[test]
    #[ignore = "needs a real OS keychain"]
    fn real_keychain_round_trip() {
        let store = KeyringStore::with_service("segue-test");
        let key = format!("k-{}", std::process::id());
        assert_eq!(store.get(&key).unwrap(), None);
        store.set(&key, "secret one").unwrap();
        assert_eq!(store.get(&key).unwrap().as_deref(), Some("secret one"));
        store.set(&key, "secret two").unwrap();
        assert_eq!(store.get(&key).unwrap().as_deref(), Some("secret two"));
        store.delete(&key).unwrap();
        assert_eq!(store.get(&key).unwrap(), None);
        store.delete(&key).unwrap();
    }
}
