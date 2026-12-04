//! Runs the phone remote server for the desktop app.
//!
//! [`RemoteHost`] watches [`RemoteState`](ndp_core::RemoteState): when the remote is turned
//! on it starts an [`ndp_remote::RemoteServer`] on the configured port, when it is turned
//! off (or the port changes, or the app quits) it stops it. A failure to start, such as a
//! port that is already in use, is kept in [`RemoteHost::error`] for the Phone remote page.
//! It also follows the current pairing code so the page can draw it.

use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::{AppContext as _, Context, Entity, Task};
use ndp_core::CoreHandle;
use ndp_remote::{PairingCode, QrMatrix, RemoteConfig, RemoteServer, RemoteStatus};

use crate::bridge::CoreModel;

/// The name this computer shows to phones.
pub fn host_name() -> String {
    let name = gethostname::gethostname().to_string_lossy().into_owned();
    let name = name.trim().trim_end_matches(".local").to_owned();
    if name.is_empty() {
        "Segue".to_owned()
    } else {
        name
    }
}

/// What the page shows about the running server.
#[derive(Clone)]
pub struct Running {
    /// Addresses, fingerprint and the advertised name.
    pub status: RemoteStatus,
}

/// The remote server and the pairing code in use.
pub struct RemoteHost {
    core: CoreHandle,
    config_dir: PathBuf,
    model: Entity<CoreModel>,
    server: Option<Arc<RemoteServer>>,
    /// The port the running server was started on.
    port: Option<u16>,
    /// The port a start failed on, so it is not retried until something changes.
    failed_port: Option<u16>,
    starting: bool,
    running: Option<Running>,
    error: Option<String>,
    code: Option<PairingCode>,
    qr: Option<QrMatrix>,
    _start: Option<Task<()>>,
    _follow: Option<Task<()>>,
}

impl RemoteHost {
    /// A host that follows `model`. It starts the server at once when the remote is
    /// already enabled.
    pub fn new(
        core: CoreHandle,
        config_dir: PathBuf,
        model: Entity<CoreModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |this, _, cx| this.sync(cx)).detach();
        let mut host = Self {
            core,
            config_dir,
            model,
            server: None,
            port: None,
            failed_port: None,
            starting: false,
            running: None,
            error: None,
            code: None,
            qr: None,
            _start: None,
            _follow: None,
        };
        host.sync(cx);
        host
    }

    /// Whether a server is running.
    pub fn is_running(&self) -> bool {
        self.server.is_some()
    }

    /// Whether a server is being started.
    pub fn is_starting(&self) -> bool {
        self.starting
    }

    /// Why the last start failed, in a sentence.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// The running server's status.
    pub fn running(&self) -> Option<&Running> {
        self.running.as_ref()
    }

    /// The pairing code in use, if the server is running.
    pub fn code(&self) -> Option<&PairingCode> {
        self.code.as_ref()
    }

    /// The code's QR modules.
    pub fn qr(&self) -> Option<&QrMatrix> {
        self.qr.as_ref()
    }

    /// Start or stop the server to match the settings.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let (enabled, port) = {
            let remote = &self.model.read(cx).remote;
            (remote.enabled, remote.port)
        };
        if !enabled {
            self.failed_port = None;
            if self.server.is_some() || self.error.is_some() || self.starting {
                self.stop(cx);
                self.error = None;
                cx.notify();
            }
            return;
        }
        if self.starting || self.failed_port == Some(port) {
            return;
        }
        if self.server.is_some() && self.port == Some(port) {
            return;
        }
        if self.server.is_some() {
            self.stop(cx);
        }
        self.start(port, cx);
    }

    fn start(&mut self, port: u16, cx: &mut Context<Self>) {
        self.starting = true;
        self.error = None;
        let core = self.core.clone();
        let config = RemoteConfig {
            config_dir: self.config_dir.clone(),
            port,
            device_name: host_name(),
            bind: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        };
        self._start = Some(cx.spawn(async move |this, cx| {
            // Making the certificate and opening the port can take a moment.
            let started = cx
                .background_spawn(async move { RemoteServer::start(core, config) })
                .await;
            this.update(cx, |this, cx| {
                this.starting = false;
                match started {
                    Ok(server) => {
                        let server = Arc::new(server);
                        let still_wanted = {
                            let remote = &this.model.read(cx).remote;
                            remote.enabled && remote.port == port
                        };
                        if !still_wanted {
                            this.shut_down(server, cx);
                            this.sync(cx);
                            return;
                        }
                        this.running = Some(Running {
                            status: server.status(),
                        });
                        this.follow(&server, cx);
                        this.server = Some(server);
                        this.port = Some(port);
                    }
                    Err(error) => {
                        tracing::warn!(%error, port, "phone remote did not start");
                        this.error = Some(start_error_message(&error.to_string(), port));
                        this.failed_port = Some(port);
                    }
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Follow the server's pairing code.
    fn follow(&mut self, server: &Arc<RemoteServer>, cx: &mut Context<Self>) {
        let pairing = server.pairing();
        let mut rx = pairing.subscribe();
        self._follow = Some(cx.spawn(async move |this, cx| {
            while rx.changed().await.is_ok() {
                let code = rx.borrow_and_update().clone();
                let qr = code.as_ref().map(|c| pairing.qr_matrix(c));
                if this
                    .update(cx, |this, cx| {
                        this.code = code;
                        this.qr = qr;
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    /// Make a fresh pairing code (when the page opens, or "New code").
    pub fn new_code(&mut self, cx: &mut Context<Self>) {
        if let Some(server) = &self.server {
            let pairing = server.pairing();
            let code = pairing.new_code();
            self.qr = Some(pairing.qr_matrix(&code));
            self.code = Some(code);
            cx.notify();
        }
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self._start = None;
        self._follow = None;
        self.starting = false;
        self.code = None;
        self.qr = None;
        self.running = None;
        self.port = None;
        if let Some(server) = self.server.take() {
            self.shut_down(server, cx);
        }
    }

    /// Stop `server` and drop its runtime off the UI thread.
    fn shut_down(&self, server: Arc<RemoteServer>, cx: &mut Context<Self>) {
        cx.background_spawn(async move {
            server.stop();
            drop(server);
        })
        .detach();
    }

    /// Stop the server and wait until it has let go of its port. For quitting.
    pub fn stop_now(&mut self) {
        self._start = None;
        self._follow = None;
        if let Some(server) = self.server.take() {
            server.stop();
        }
        self.running = None;
        self.code = None;
        self.qr = None;
    }
}

/// A sentence for the page when the server could not start.
fn start_error_message(error: &str, port: u16) -> String {
    let lower = error.to_lowercase();
    if lower.contains("in use") {
        format!("Port {port} is already in use. Choose another port below.")
    } else if lower.contains("permission") {
        format!("This computer does not allow using port {port}. Choose another port below.")
    } else {
        format!("The remote could not start: {error}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_errors_name_the_port() {
        let msg = start_error_message("cannot bind 0.0.0.0:8484: Address already in use", 8484);
        assert!(
            msg.contains("8484") && msg.contains("already in use"),
            "{msg}"
        );
        let msg = start_error_message("cannot bind: Permission denied", 80);
        assert!(msg.contains("does not allow"), "{msg}");
        assert!(start_error_message("tls: bad", 1).contains("tls: bad"));
    }

    #[test]
    fn host_name_is_never_empty() {
        assert!(!host_name().is_empty());
    }
}
