//! Local network facts: host name and the addresses a phone can reach.

use std::net::{IpAddr, SocketAddr};

/// The machine's host name, or `segue` when it has none.
pub(crate) fn hostname() -> String {
    let name = gethostname::gethostname().to_string_lossy().into_owned();
    let name = name.trim().trim_end_matches(".local").to_owned();
    if name.is_empty() {
        "segue".into()
    } else {
        name
    }
}

/// `hostname` reduced to what a DNS label may hold.
pub(crate) fn dns_label(name: &str) -> String {
    let label: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let label = label.trim_matches('-');
    if label.is_empty() {
        "segue".into()
    } else {
        label.chars().take(63).collect()
    }
}

fn interface_ips() -> Vec<IpAddr> {
    if_addrs::get_if_addrs()
        .map(|list| list.into_iter().map(|i| i.ip()).collect())
        .unwrap_or_default()
}

/// Every address of this machine, for the certificate's alternative names.
pub(crate) fn all_ips(bind: IpAddr) -> Vec<IpAddr> {
    let mut ips = interface_ips();
    if !bind.is_unspecified() {
        ips.push(bind);
    }
    ips.sort();
    ips.dedup();
    ips
}

fn usable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified(),
        IpAddr::V6(v6) => {
            !v6.is_loopback() && !v6.is_unspecified() && (v6.segments()[0] & 0xffc0) != 0xfe80
        }
    }
}

/// The socket addresses a phone on the network can use to reach a server
/// bound to `bind:port`. A specific bind address stands for itself; an
/// unspecified one expands to the machine's usable interface addresses
/// (loopback only when there is nothing else).
pub(crate) fn reachable_addrs(bind: IpAddr, port: u16) -> Vec<SocketAddr> {
    if !bind.is_unspecified() {
        return vec![SocketAddr::new(bind, port)];
    }
    let mut ips: Vec<IpAddr> = interface_ips()
        .into_iter()
        .filter(|ip| usable(*ip) && (bind.is_ipv6() || ip.is_ipv4()))
        .collect();
    ips.sort_by_key(|ip| (ip.is_ipv6(), *ip));
    ips.dedup();
    if ips.is_empty() {
        ips.push(match bind {
            IpAddr::V4(_) => IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            IpAddr::V6(_) => IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
        });
    }
    ips.into_iter()
        .map(|ip| SocketAddr::new(ip, port))
        .collect()
}
