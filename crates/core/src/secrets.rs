//! Where passwords and tokens live.
//!
//! Core never touches the OS keychain itself. The app adapts the platform
//! keyring to [`SecretStore`] and passes it in [`CoreConfig`](crate::CoreConfig).

use std::collections::HashMap;
use std::sync::Mutex;

use crate::error::Result;

/// A key-value store for secrets.
///
/// Keys look like `server:<url>:<user>`. Implementations must be safe to call
/// from any thread and may block (keyring calls do), so core calls them from
/// blocking tasks.
pub trait SecretStore: Send + Sync {
    /// The value for `key`, or `None` when absent.
    fn get(&self, key: &str) -> Result<Option<String>>;
    /// Stores `value`, replacing any earlier one.
    fn set(&self, key: &str, value: &str) -> Result<()>;
    /// Removes `key`. Removing an absent key is not an error.
    fn delete(&self, key: &str) -> Result<()>;
}

/// A [`SecretStore`] that keeps everything in memory. For tests and headless
/// runs; nothing survives the process.
#[derive(Debug, Default)]
pub struct MemorySecretStore {
    values: Mutex<HashMap<String, String>>,
}

impl MemorySecretStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// The keys currently stored, sorted.
    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.lock().keys().cloned().collect();
        keys.sort();
        keys
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl SecretStore for MemorySecretStore {
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.lock().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        self.lock().insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<()> {
        self.lock().remove(key);
        Ok(())
    }
}

/// The key under which the credentials of an account are stored.
pub fn account_key(url: &str, user: &str) -> String {
    format!("server:{}:{user}", url.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_round_trip() {
        let s = MemorySecretStore::new();
        assert_eq!(s.get("a").unwrap(), None);
        s.set("a", "1").unwrap();
        s.set("a", "2").unwrap();
        assert_eq!(s.get("a").unwrap().as_deref(), Some("2"));
        s.delete("a").unwrap();
        s.delete("a").unwrap();
        assert_eq!(s.get("a").unwrap(), None);
    }

    #[test]
    fn account_key_ignores_trailing_slash() {
        assert_eq!(
            account_key("http://x:4533/", "me"),
            "server:http://x:4533:me"
        );
    }
}
