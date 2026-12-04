//! A desktop without a window, for testing the phone remote.
//!
//! Starts a real core with the null audio output, optionally signs in to
//! Navidrome, starts the remote server and prints JSON lines:
//!
//! ```text
//! cargo run --locked -p ndp-remote --example headless -- --port 47290
//! curl -k https://127.0.0.1:47290/remote/v1/capabilities
//! ```
//!
//! Options: `--port <n>` (default 0, any free port), `--data <dir>` (default
//! a temporary directory removed on exit), `--name <text>`. With
//! `NDP_NAVIDROME_URL`, `NDP_NAVIDROME_USER` and `NDP_NAVIDROME_PASSWORD` set
//! (see `tool/navidrome-fixture.sh`), it connects and syncs first. It prints
//! a `ready` line and a fresh `pairing` line (and another each time the code
//! is replaced), then runs until Ctrl+C.

use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ndp_audio::{NullOutputConfig, OutputSelection};
use ndp_core::{
    AccountCommand, Core, CoreConfig, Event, LibraryCommand, LibraryEvent, MemorySecretStore,
    SyncKind,
};
use ndp_remote::{PairingCode, RemoteConfig, RemoteServer};
use serde_json::json;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn print_code(code: &PairingCode) {
    println!(
        "{}",
        json!({"event": "pairing", "code": code.code, "display": code.display,
               "qrPayload": code.qr_payload})
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = arg(&args, "--port").map_or(Ok(0), |p| p.parse())?;
    let name = arg(&args, "--name").unwrap_or_else(|| "Headless Segue".into());
    let temp = tempfile::tempdir()?;
    let root = arg(&args, "--data").map_or_else(|| temp.path().to_owned(), PathBuf::from);

    let core = Core::start(CoreConfig {
        config_dir: root.join("config"),
        data_dir: root.join("data"),
        cache_dir: root.join("cache"),
        device_name: name.clone(),
        secrets: Arc::new(MemorySecretStore::new()),
        audio_output: OutputSelection::Null(NullOutputConfig {
            sample_rate: 48_000,
            channels: 2,
            realtime: true,
            capture: None,
        }),
    })?;

    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    if let (Some(url), Some(user), Some(password)) = (
        env("NDP_NAVIDROME_URL"),
        env("NDP_NAVIDROME_USER"),
        env("NDP_NAVIDROME_PASSWORD"),
    ) {
        let mut events = core.subscribe();
        core.send_blocking(AccountCommand::Connect {
            url,
            username: user,
            password,
            api_key: None,
        })?;
        // A first connect starts a full sync by itself; ask again if none runs.
        let _ = core.send_blocking(LibraryCommand::SyncNow {
            kind: SyncKind::Full,
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(180);
        while std::time::Instant::now() < deadline {
            match events.try_recv() {
                Ok(ev) => {
                    if let Event::Library(LibraryEvent::SyncFinished {
                        ok, songs, albums, ..
                    }) = ev.event
                    {
                        println!(
                            "{}",
                            json!({"event": "synced", "ok": ok, "songs": songs, "albums": albums})
                        );
                        break;
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }

    let server = RemoteServer::start(
        core.clone(),
        RemoteConfig {
            config_dir: root.join("remote"),
            port,
            device_name: name,
            bind: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        },
    )?;
    let status = server.status();
    println!(
        "{}",
        json!({"event": "ready", "port": status.port, "fingerprint": status.fingerprint_sha256_hex,
               "addresses": status.listening_addrs.iter().map(ToString::to_string).collect::<Vec<_>>(),
               "name": status.advertised_name, "mdns": status.mdns_active})
    );
    let pairing = server.pairing();
    let first = pairing.new_code();
    print_code(&first);
    let mut rx = pairing.subscribe();

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let mut last = first.code;
        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
                _ = tokio::time::sleep(Duration::from_secs(1)) => {
                    // Codes last two minutes and work once: keep one fresh.
                    let code = pairing.current().unwrap_or_else(|| pairing.new_code());
                    if code.code != last {
                        print_code(&code);
                        last = code.code;
                    }
                    let _ = rx.borrow_and_update();
                }
            }
        }
    });
    server.stop();
    core.shutdown();
    Ok(())
}
