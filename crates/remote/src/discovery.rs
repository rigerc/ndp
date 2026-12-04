//! mDNS advertisement: `_segue._tcp.local.`.
//!
//! The instance name is the desktop's advertised name. TXT records:
//! `v=1` (protocol), `fp=<sha256 hex>` (certificate fingerprint) and
//! `id=<stable desktop id>`. The port is in the SRV record; the addresses
//! follow the machine's interfaces.

use std::net::IpAddr;

use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};

/// The DNS-SD service type.
pub const SERVICE_TYPE: &str = "_segue._tcp.local.";

/// A running advertisement. Dropping it withdraws the service.
pub struct Advertisement {
    daemon: ServiceDaemon,
    fullname: String,
}

/// What to advertise.
pub struct Advert<'a> {
    /// Instance name shown to the user.
    pub name: &'a str,
    /// Host label (no dots), used for `<label>.local.`.
    pub host_label: &'a str,
    /// Port of the HTTPS server.
    pub port: u16,
    /// The address the server is bound to; unspecified means every interface.
    pub bind: IpAddr,
    /// Lower-case hex SHA-256 of the certificate.
    pub fingerprint: &'a str,
    /// Stable desktop id.
    pub id: &'a str,
}

impl Advertisement {
    /// Starts the advertisement on a daemon thread of its own.
    ///
    /// # Errors
    ///
    /// When the mDNS daemon cannot start (no multicast-capable interface).
    pub fn start(advert: &Advert<'_>) -> Result<Self, mdns_sd::Error> {
        let daemon = ServiceDaemon::new()?;
        if advert.bind.is_loopback() {
            // A loopback-only server (tests, SSH tunnels) is advertised on loopback.
            daemon.enable_interface(IfKind::LoopbackV4)?;
            daemon.enable_interface(IfKind::LoopbackV6)?;
        }
        let props = [("v", "1"), ("fp", advert.fingerprint), ("id", advert.id)];
        let host = format!("{}.local.", advert.host_label);
        let ip = if advert.bind.is_unspecified() {
            String::new()
        } else {
            advert.bind.to_string()
        };
        let mut info = ServiceInfo::new(
            SERVICE_TYPE,
            advert.name,
            &host,
            ip.as_str(),
            advert.port,
            &props[..],
        )?;
        if advert.bind.is_unspecified() {
            info = info.enable_addr_auto();
        }
        let fullname = info.get_fullname().to_owned();
        daemon.register(info)?;
        Ok(Self { daemon, fullname })
    }

    /// Withdraws the service and stops the daemon.
    pub fn stop(&self) {
        if let Ok(rx) = self.daemon.unregister(&self.fullname) {
            let _ = rx.recv_timeout(std::time::Duration::from_millis(500));
        }
        let _ = self.daemon.shutdown();
    }
}

impl Drop for Advertisement {
    fn drop(&mut self) {
        self.stop();
    }
}
