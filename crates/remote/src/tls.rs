//! The self-signed certificate and the TLS server configuration.
//!
//! The certificate is made on first start and kept in the config directory
//! (`remote-cert.pem`, `remote-key.pem` with mode 0600 on Unix). It is reused
//! afterwards, because paired phones pin its SHA-256 fingerprint. Names in the
//! certificate are informative only: phones pin the fingerprint and do not
//! check names, so a changed IP address does not invalidate it.

use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair, SanType};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use sha2::{Digest, Sha256};

use crate::error::{RemoteError, Result};

/// File name of the certificate in the config directory.
pub const CERT_FILE: &str = "remote-cert.pem";
/// File name of the private key in the config directory.
pub const KEY_FILE: &str = "remote-key.pem";

/// A loaded certificate and its key.
pub struct Identity {
    /// The certificate in DER.
    pub cert: CertificateDer<'static>,
    /// The private key.
    pub key: PrivateKeyDer<'static>,
    /// Lower-case hex SHA-256 of `cert`.
    pub fingerprint: String,
}

/// Lower-case hex SHA-256 of a DER certificate.
pub fn fingerprint_hex(der: &[u8]) -> String {
    hex::encode(Sha256::digest(der))
}

/// Loads the certificate from `dir`, making it first when it is missing or
/// unreadable. `names` are the DNS names and addresses to put in the
/// subject alternative names of a new certificate.
pub fn load_or_create(dir: &Path, names: &[String], ips: &[IpAddr]) -> Result<Identity> {
    let cert_path = dir.join(CERT_FILE);
    let key_path = dir.join(KEY_FILE);
    if let Some(identity) = load(&cert_path, &key_path) {
        return Ok(identity);
    }
    std::fs::create_dir_all(dir)?;
    let (cert_pem, key_pem) = generate(names, ips)?;
    write_private(&key_path, key_pem.as_bytes())?;
    std::fs::write(&cert_path, cert_pem)?;
    load(&cert_path, &key_path)
        .ok_or_else(|| RemoteError::Certificate("the new certificate cannot be read back".into()))
}

fn load(cert_path: &PathBuf, key_path: &PathBuf) -> Option<Identity> {
    let cert_pem = std::fs::read(cert_path).ok()?;
    let key_pem = std::fs::read(key_path).ok()?;
    let cert = match CertificateDer::from_pem_slice(&cert_pem) {
        Ok(c) => c,
        Err(error) => {
            tracing::warn!(%error, "remote certificate unreadable; making a new one");
            return None;
        }
    };
    let key = match PrivateKeyDer::from_pem_slice(&key_pem) {
        Ok(k) => k,
        Err(error) => {
            tracing::warn!(%error, "remote key unreadable; making a new certificate");
            return None;
        }
    };
    let fingerprint = fingerprint_hex(&cert);
    Some(Identity {
        cert,
        key,
        fingerprint,
    })
}

fn generate(names: &[String], ips: &[IpAddr]) -> Result<(String, String)> {
    let certificate = |e: rcgen::Error| RemoteError::Certificate(e.to_string());
    let mut params = CertificateParams::new(Vec::<String>::new()).map_err(certificate)?;
    let mut sans = Vec::new();
    for name in names {
        if let Ok(dns) = name.clone().try_into() {
            sans.push(SanType::DnsName(dns));
        }
    }
    sans.extend(ips.iter().copied().map(SanType::IpAddress));
    params.subject_alt_names = sans;
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "Segue desktop remote");
    dn.push(DnType::OrganizationName, "Segue");
    params.distinguished_name = dn;
    params.not_before = rcgen::date_time_ymd(2024, 1, 1);
    params.not_after = rcgen::date_time_ymd(2124, 1, 1);
    let key = KeyPair::generate().map_err(certificate)?;
    let cert = params.self_signed(&key).map_err(certificate)?;
    Ok((cert.pem(), key.serialize_pem()))
}

#[cfg(unix)]
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    // An existing file keeps its old mode through `open`.
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}

/// The rustls server configuration: TLS 1.2 and 1.3, ALPN `h2` and
/// `http/1.1`.
pub fn server_config(identity: &Identity) -> Result<Arc<rustls::ServerConfig>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(vec![identity.cert.clone()], identity.key.clone_key())?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(Arc::new(config))
}
