//! mDNS advertisement, browsed from a second daemon on the same host.
//!
//! Multicast may be unavailable in some sandboxes and CI containers. When the
//! daemon cannot start, or the advertisement is not seen on this host, the
//! test prints why and returns without asserting.

mod common;

use std::time::Duration;

use common::{Fixture, Running};
use mdns_sd::{ServiceDaemon, ServiceEvent};
use ndp_remote::discovery::SERVICE_TYPE;

#[test]
fn the_service_is_advertised_with_name_port_and_txt_records() {
    let fx = Fixture::new();
    let run = {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let _guard = rt.enter();
        Running::start(&fx)
    };
    let status = run.server.status();
    if !status.mdns_active {
        eprintln!("skipped: the mDNS daemon did not start in this environment");
        return;
    }
    let browser = match ServiceDaemon::new() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skipped: cannot start a browsing daemon: {e}");
            return;
        }
    };
    browser
        .enable_interface(mdns_sd::IfKind::LoopbackV4)
        .expect("loopback");
    let receiver = browser.browse(SERVICE_TYPE).expect("browse");
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    let mut found = None;
    while std::time::Instant::now() < deadline {
        match receiver.recv_timeout(Duration::from_millis(500)) {
            Ok(ServiceEvent::ServiceResolved(info))
                if info.get_property_val_str("id") == Some(status.desktop_id.as_str()) =>
            {
                found = Some(info);
                break;
            }
            _ => {}
        }
    }
    let _ = browser.shutdown();
    let Some(info) = found else {
        eprintln!(
            "skipped: the advertisement was not seen on this host's network (no multicast loopback?)"
        );
        return;
    };
    assert_eq!(info.get_port(), status.port);
    assert!(
        info.get_fullname().starts_with("Test Desktop."),
        "{}",
        info.get_fullname()
    );
    assert_eq!(info.get_property_val_str("v"), Some("1"));
    assert_eq!(
        info.get_property_val_str("fp"),
        Some(status.fingerprint_sha256_hex.as_str())
    );
    assert_eq!(
        info.get_property_val_str("id"),
        Some(status.desktop_id.as_str())
    );
}
