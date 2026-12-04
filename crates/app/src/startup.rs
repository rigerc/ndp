//! Process start-up: directories, secrets and the core.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context as _, Result};
use ndp_audio::{NullOutputConfig, OutputSelection};
use ndp_core::{Core, CoreConfig, CoreError, CoreHandle, MemorySecretStore, SecretStore};
use ndp_platform::{AppDirs, KeyringStore};

/// When set, all state lives under this directory and secrets stay in memory. For
/// tests and screenshots: it never touches the real config or keyring.
pub const CONFIG_ROOT_ENV: &str = "NDP_CONFIG_ROOT";

/// Adapts the OS keyring to the secret store core expects.
pub struct KeyringSecrets(KeyringStore);

impl KeyringSecrets {
    /// The keyring store for service `segue`.
    pub fn new() -> Self {
        Self(KeyringStore::new())
    }
}

impl Default for KeyringSecrets {
    fn default() -> Self {
        Self::new()
    }
}

fn secret_error(error: ndp_platform::Error) -> CoreError {
    CoreError::Unavailable(format!("keyring: {error}"))
}

impl SecretStore for KeyringSecrets {
    fn get(&self, key: &str) -> ndp_core::Result<Option<String>> {
        self.0.get(key).map_err(secret_error)
    }

    fn set(&self, key: &str, value: &str) -> ndp_core::Result<()> {
        self.0.set(key, value).map_err(secret_error)
    }

    fn delete(&self, key: &str) -> ndp_core::Result<()> {
        self.0.delete(key).map_err(secret_error)
    }
}

/// How to start core.
#[derive(Debug, Clone, Default)]
pub struct StartOptions {
    /// Use the software output instead of a sound device.
    pub null_audio: bool,
    /// Keep everything under this directory with in-memory secrets.
    pub config_root: Option<PathBuf>,
}

impl StartOptions {
    /// Options from the command line flags and the environment.
    pub fn from_env(null_audio: bool) -> Self {
        Self {
            null_audio,
            config_root: std::env::var_os(CONFIG_ROOT_ENV)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
        }
    }
}

/// A name for this computer, used to label the server grant.
fn device_name() -> String {
    for var in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(name) = std::env::var(var)
            && !name.trim().is_empty()
        {
            return name.trim().to_owned();
        }
    }
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "this computer".to_owned())
}

/// The directory that holds settings and the remote's certificate, as [`start_core`]
/// resolves it.
pub fn config_dir(options: &StartOptions) -> Result<PathBuf> {
    let dirs = match &options.config_root {
        Some(root) => AppDirs::under(root),
        None => AppDirs::new().context("no home directory")?,
    };
    Ok(dirs.config_dir().context("config dir")?.to_owned())
}

/// Start core: resolve directories, adapt the secret store and pick the output.
pub fn start_core(options: &StartOptions) -> Result<CoreHandle> {
    let (dirs, secrets): (AppDirs, Arc<dyn SecretStore>) = match &options.config_root {
        Some(root) => {
            tracing::info!(root = %root.display(), "using a throwaway config root");
            (AppDirs::under(root), Arc::new(MemorySecretStore::new()))
        }
        None => (
            AppDirs::new().context("no home directory")?,
            Arc::new(KeyringSecrets::new()),
        ),
    };
    let audio_output = if options.null_audio {
        tracing::info!("using the null audio output");
        OutputSelection::Null(NullOutputConfig {
            realtime: true,
            ..NullOutputConfig::default()
        })
    } else {
        OutputSelection::Default
    };
    let core = Core::start(CoreConfig {
        config_dir: dirs.config_dir().context("config dir")?.to_owned(),
        data_dir: dirs.data_dir().context("data dir")?.to_owned(),
        cache_dir: dirs.cache_dir().context("cache dir")?.to_owned(),
        device_name: device_name(),
        secrets,
        audio_output,
    })
    .context("could not start the player core")?;
    Ok(core)
}
