//! Pairing codes, the proof for the typed-code path, rate limiting and the QR
//! payload.
//!
//! # Rules
//!
//! * A code is six digits, valid for [`CODE_TTL`] (two minutes) and works
//!   once. Only one code is active at a time; making a new one replaces it.
//! * After [`MAX_WRONG_ATTEMPTS`] wrong attempts the active code is dropped
//!   and replaced by a fresh one (the desktop UI sees it through
//!   [`PairingHandle::subscribe`]).
//! * `POST /pair` is limited to [`PAIR_LIMIT`] requests per minute per client
//!   address, whether they are right or wrong.
//!
//! # The two proofs
//!
//! * **QR path.** The phone scans the QR code, pins the fingerprint from it
//!   and sends the code itself in `code` over that pinned TLS connection.
//! * **Typed-code path.** The phone learns address and fingerprint from mDNS
//!   and the user types the code. The phone sends no code: it sends a random
//!   `nonce` and
//!   `proof = hex(HMAC-SHA256(key = code, msg = fingerprint_hex || nonce))`
//!   where `fingerprint_hex` is the fingerprint *the phone saw* (lower-case
//!   hex) and both `code` and `nonce` are their UTF-8 text. The desktop
//!   recomputes it with its **own** fingerprint and compares in constant time.
//!   A machine that spoofs mDNS and relays the request has a different
//!   certificate, so the phone's `fingerprint_hex` differs and the proof
//!   fails.
//!
//! # QR payload
//!
//! ```text
//! segue://pair?h=<host>&a=<ip:port[,ip:port...]>&fp=<sha256 hex>&c=<code>&n=<name>
//! ```
//!
//! `h` is the desktop's host name, `a` lists its reachable socket addresses
//! (IPv6 as `[addr]:port`), `fp` the lower-case hex SHA-256 of its
//! certificate, `c` the six-digit code and `n` the advertised name. Values are
//! percent-encoded; `,` and `:` separate list items and are left as they are.
//! A phone tries the addresses in order, pins `fp` and sends `code` to
//! `POST /remote/v1/pair`.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use hmac::{Hmac, KeyInit, Mac};
use qrcode::render::svg;
use qrcode::{Color, EcLevel, QrCode};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use tokio::sync::watch;

/// How long a code lives.
pub const CODE_TTL: Duration = Duration::from_secs(120);
/// Wrong attempts before the code is replaced.
pub const MAX_WRONG_ATTEMPTS: u32 = 5;
/// Pairing requests allowed per address per [`PAIR_WINDOW`].
pub const PAIR_LIMIT: usize = 10;
/// The rate limit window.
pub const PAIR_WINDOW: Duration = Duration::from_secs(60);

/// A code the user can show or type, with everything to render it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingCode {
    /// Six digits, for example `482913`.
    pub code: String,
    /// The same, grouped for reading: `482 913`.
    pub display: String,
    /// When the code stops working.
    pub expires_at: SystemTime,
    /// The `segue://pair?...` text to put in a QR code.
    pub qr_payload: String,
}

impl PairingCode {
    /// Time left, zero once expired.
    pub fn remaining(&self) -> Duration {
        self.expires_at
            .duration_since(SystemTime::now())
            .unwrap_or_default()
    }
}

/// A QR code as a square grid of modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// Modules per side (no quiet zone).
    pub width: usize,
    /// `width * width` modules, row by row; `true` is dark.
    pub modules: Vec<bool>,
}

impl QrMatrix {
    /// Whether the module at (`x`, `y`) is dark. Out of range is light.
    pub fn dark(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.width && self.modules[y * self.width + x]
    }
}

/// What the QR payload says about this desktop.
#[derive(Debug, Clone)]
pub(crate) struct QrContext {
    pub host: String,
    pub name: String,
    pub fingerprint: String,
    pub bind: IpAddr,
    pub port: u16,
}

impl QrContext {
    pub(crate) fn addresses(&self) -> Vec<SocketAddr> {
        crate::net::reachable_addrs(self.bind, self.port)
    }

    fn payload(&self, code: &str) -> String {
        let addrs = self
            .addresses()
            .iter()
            .map(|a| encode_component(&a.to_string()))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "segue://pair?h={}&a={}&fp={}&c={}&n={}",
            encode_component(&self.host),
            addrs,
            self.fingerprint,
            code,
            encode_component(&self.name),
        )
    }
}

/// Percent-encodes everything but unreserved characters, `:` and `.`.
fn encode_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(b as char);
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

struct Active {
    code: String,
    expires: Instant,
    wrong: u32,
}

#[derive(Default)]
struct Inner {
    active: Option<Active>,
    hits: HashMap<IpAddr, VecDeque<Instant>>,
}

/// What a pairing attempt sent.
#[derive(Debug, Clone)]
pub(crate) enum Attempt<'a> {
    /// The code itself (QR path).
    Code(&'a str),
    /// A proof and the nonce it covers (typed-code path).
    Proof { proof: &'a str, nonce: &'a str },
}

/// The result of checking an attempt.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Accepted; the code is used up.
    Accepted,
    /// Wrong, expired or no code active.
    Rejected,
}

/// Pairing state shared by the HTTP handlers and the app-facing handle.
pub(crate) struct PairingState {
    inner: Mutex<Inner>,
    tx: watch::Sender<Option<PairingCode>>,
    ctx: QrContext,
    ttl: Duration,
}

impl PairingState {
    pub(crate) fn new(ctx: QrContext) -> Self {
        Self::with_ttl(ctx, CODE_TTL)
    }

    pub(crate) fn with_ttl(ctx: QrContext, ttl: Duration) -> Self {
        Self {
            inner: Mutex::default(),
            tx: watch::channel(None).0,
            ctx,
            ttl,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Replaces the active code with a fresh one.
    pub(crate) fn new_code(&self, now: Instant) -> PairingCode {
        let mut inner = self.lock();
        self.replace(&mut inner, now)
    }

    fn replace(&self, inner: &mut Inner, now: Instant) -> PairingCode {
        let old = inner.active.as_ref().map(|a| a.code.clone());
        let code = loop {
            let n: u32 = rand::random_range(0..1_000_000);
            let candidate = format!("{n:06}");
            if old.as_deref() != Some(candidate.as_str()) {
                break candidate;
            }
        };
        let expires_at = SystemTime::now() + self.ttl;
        inner.active = Some(Active {
            code: code.clone(),
            expires: now + self.ttl,
            wrong: 0,
        });
        let pairing = PairingCode {
            display: format!("{} {}", &code[..3], &code[3..]),
            qr_payload: self.ctx.payload(&code),
            code,
            expires_at,
        };
        self.tx.send_replace(Some(pairing.clone()));
        pairing
    }

    /// The code that works now, if any.
    pub(crate) fn current(&self, now: Instant) -> Option<PairingCode> {
        let inner = self.lock();
        let active = inner.active.as_ref().filter(|a| a.expires > now)?;
        self.tx.borrow().clone().filter(|c| c.code == active.code)
    }

    pub(crate) fn subscribe(&self) -> watch::Receiver<Option<PairingCode>> {
        self.tx.subscribe()
    }

    /// Counts a request from `ip`; `Err(seconds)` when over the limit.
    pub(crate) fn rate_limit(&self, ip: IpAddr, now: Instant) -> Result<(), u64> {
        let mut inner = self.lock();
        if inner.hits.len() > 4096 {
            inner.hits.retain(|_, q| {
                q.back()
                    .is_some_and(|t| now.duration_since(*t) < PAIR_WINDOW)
            });
        }
        let queue = inner.hits.entry(ip).or_default();
        while queue
            .front()
            .is_some_and(|t| now.duration_since(*t) >= PAIR_WINDOW)
        {
            queue.pop_front();
        }
        if queue.len() >= PAIR_LIMIT {
            let oldest = queue.front().copied().unwrap_or(now);
            let wait = PAIR_WINDOW.saturating_sub(now.duration_since(oldest));
            return Err(wait.as_secs().max(1));
        }
        queue.push_back(now);
        Ok(())
    }

    /// Checks an attempt against the active code and this desktop's own
    /// fingerprint. Accepting consumes the code; the fifth wrong attempt
    /// replaces it.
    pub(crate) fn verify(&self, attempt: &Attempt<'_>, now: Instant) -> Verdict {
        let mut inner = self.lock();
        let Some(active) = inner.active.as_mut() else {
            return Verdict::Rejected;
        };
        if active.expires <= now {
            inner.active = None;
            self.tx.send_replace(None);
            return Verdict::Rejected;
        }
        let ok = match attempt {
            Attempt::Code(given) => ct_eq(given.as_bytes(), active.code.as_bytes()),
            Attempt::Proof { proof, nonce } => {
                let expected = pairing_proof(&active.code, &self.ctx.fingerprint, nonce);
                ct_eq(proof.to_ascii_lowercase().as_bytes(), expected.as_bytes())
            }
        };
        if ok {
            inner.active = None;
            self.tx.send_replace(None);
            return Verdict::Accepted;
        }
        active.wrong += 1;
        if active.wrong >= MAX_WRONG_ATTEMPTS {
            tracing::warn!("pairing code replaced after too many wrong attempts");
            self.replace(&mut inner, now);
        }
        Verdict::Rejected
    }
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.ct_eq(b).into()
}

/// The proof a phone sends on the typed-code path:
/// `hex(HMAC-SHA256(key = code, msg = fingerprint_hex || nonce))`.
///
/// `fingerprint_hex` is the lower-case hex SHA-256 of the certificate the
/// phone saw. Public so tests and tools can build requests.
pub fn pairing_proof(code: &str, fingerprint_hex: &str, nonce: &str) -> String {
    // HMAC accepts keys of any length, so `new_from_slice` cannot fail.
    let mut mac = Hmac::<Sha256>::new_from_slice(code.as_bytes())
        .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
    mac.update(fingerprint_hex.as_bytes());
    mac.update(nonce.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// What the desktop app uses to show a pairing code.
#[derive(Clone)]
pub struct PairingHandle {
    state: Arc<PairingState>,
}

impl PairingHandle {
    pub(crate) fn new(state: Arc<PairingState>) -> Self {
        Self { state }
    }

    /// Makes a fresh code, replacing any active one. Call it when the pairing
    /// page opens.
    pub fn new_code(&self) -> PairingCode {
        self.state.new_code(Instant::now())
    }

    /// The code that works right now, or `None` when there is none or it
    /// expired.
    pub fn current(&self) -> Option<PairingCode> {
        self.state.current(Instant::now())
    }

    /// Follows the active code: it changes when a code is made, replaced
    /// after wrong attempts, used or expired (the expiry itself is not
    /// announced; compare [`PairingCode::expires_at`]). The receiver works
    /// without a Tokio context.
    pub fn subscribe(&self) -> watch::Receiver<Option<PairingCode>> {
        self.state.subscribe()
    }

    /// Renders the QR code for `code` as a standalone SVG.
    pub fn qr_svg(&self, code: &PairingCode) -> String {
        qr_svg(code)
    }

    /// The QR code for `code` as a module grid, for custom drawing.
    pub fn qr_matrix(&self, code: &PairingCode) -> QrMatrix {
        qr_matrix(code)
    }
}

fn qr(code: &PairingCode) -> Option<QrCode> {
    QrCode::with_error_correction_level(code.qr_payload.as_bytes(), EcLevel::M).ok()
}

/// Renders the QR code of `code` as SVG. Empty when the payload does not fit
/// a QR code (it always does for real payloads).
pub fn qr_svg(code: &PairingCode) -> String {
    qr(code)
        .map(|q| {
            q.render::<svg::Color>()
                .min_dimensions(256, 256)
                .quiet_zone(true)
                .dark_color(svg::Color("#000000"))
                .light_color(svg::Color("#ffffff"))
                .build()
        })
        .unwrap_or_default()
}

/// The module grid of the QR code of `code`.
pub fn qr_matrix(code: &PairingCode) -> QrMatrix {
    match qr(code) {
        Some(q) => QrMatrix {
            width: q.width(),
            modules: q
                .to_colors()
                .into_iter()
                .map(|c| c == Color::Dark)
                .collect(),
        },
        None => QrMatrix {
            width: 0,
            modules: Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn state() -> PairingState {
        PairingState::new(QrContext {
            host: "desk top".into(),
            name: "Studio Mac".into(),
            fingerprint: "ab".repeat(32),
            bind: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 4711,
        })
    }

    #[test]
    fn code_is_six_digits_and_grouped() {
        let s = state();
        let c = s.new_code(Instant::now());
        assert_eq!(c.code.len(), 6);
        assert!(c.code.bytes().all(|b| b.is_ascii_digit()));
        assert_eq!(c.display, format!("{} {}", &c.code[..3], &c.code[3..]));
    }

    #[test]
    fn qr_payload_has_every_field_percent_encoded() {
        let s = state();
        let c = s.new_code(Instant::now());
        assert_eq!(
            c.qr_payload,
            format!(
                "segue://pair?h=desk%20top&a=127.0.0.1:4711&fp={}&c={}&n=Studio%20Mac",
                "ab".repeat(32),
                c.code
            )
        );
    }

    #[test]
    fn code_works_once() {
        let s = state();
        let now = Instant::now();
        let c = s.new_code(now);
        assert_eq!(s.verify(&Attempt::Code(&c.code), now), Verdict::Accepted);
        assert_eq!(s.verify(&Attempt::Code(&c.code), now), Verdict::Rejected);
        assert!(s.current(now).is_none());
    }

    #[test]
    fn code_expires_after_two_minutes() {
        let s = state();
        let now = Instant::now();
        let c = s.new_code(now);
        let late = now + CODE_TTL;
        assert_eq!(s.verify(&Attempt::Code(&c.code), late), Verdict::Rejected);
        let c = s.new_code(now);
        let almost = now + CODE_TTL - Duration::from_secs(1);
        assert_eq!(s.verify(&Attempt::Code(&c.code), almost), Verdict::Accepted);
    }

    #[test]
    fn fifth_wrong_attempt_replaces_the_code() {
        let s = state();
        let now = Instant::now();
        let c = s.new_code(now);
        let wrong = if c.code == "000000" {
            "000001"
        } else {
            "000000"
        };
        for _ in 0..MAX_WRONG_ATTEMPTS {
            assert_eq!(s.verify(&Attempt::Code(wrong), now), Verdict::Rejected);
        }
        assert_eq!(s.verify(&Attempt::Code(&c.code), now), Verdict::Rejected);
        let fresh = s.current(now).expect("a replacement code is active");
        assert_ne!(fresh.code, c.code);
        assert_eq!(
            s.verify(&Attempt::Code(&fresh.code), now),
            Verdict::Accepted
        );
    }

    #[test]
    fn four_wrong_attempts_keep_the_code() {
        let s = state();
        let now = Instant::now();
        let c = s.new_code(now);
        for _ in 0..MAX_WRONG_ATTEMPTS - 1 {
            s.verify(&Attempt::Code("not a code"), now);
        }
        assert_eq!(s.verify(&Attempt::Code(&c.code), now), Verdict::Accepted);
    }

    #[test]
    fn proof_must_cover_the_desktops_own_fingerprint() {
        let s = state();
        let now = Instant::now();
        let c = s.new_code(now);
        let own = "ab".repeat(32);
        let good = pairing_proof(&c.code, &own, "nonce-12345678");
        let spoofed = pairing_proof(&c.code, &"cd".repeat(32), "nonce-12345678");
        assert_eq!(
            s.verify(
                &Attempt::Proof {
                    proof: &spoofed,
                    nonce: "nonce-12345678"
                },
                now
            ),
            Verdict::Rejected
        );
        assert_eq!(
            s.verify(
                &Attempt::Proof {
                    proof: &good.to_ascii_uppercase(),
                    nonce: "nonce-12345678"
                },
                now
            ),
            Verdict::Accepted
        );
    }

    #[test]
    fn proof_known_answer() {
        // Computed independently (Python hmac) so the Dart client can check
        // its implementation against the same vector.
        assert_eq!(
            pairing_proof("482913", &"ab".repeat(32), "nonce-12345678"),
            "d1749ae64610039a1f2439317a0300e7e4cca16a6c14e74611958b575c7ee8f7"
        );
    }

    #[test]
    fn rate_limit_is_per_address_and_slides() {
        let s = state();
        let a: IpAddr = "10.0.0.1".parse().unwrap();
        let b: IpAddr = "10.0.0.2".parse().unwrap();
        let t0 = Instant::now();
        for i in 0..PAIR_LIMIT {
            assert!(
                s.rate_limit(a, t0 + Duration::from_millis(i as u64))
                    .is_ok()
            );
        }
        let wait = s.rate_limit(a, t0 + Duration::from_secs(1)).unwrap_err();
        assert!((58..=60).contains(&wait), "{wait}");
        assert!(s.rate_limit(b, t0).is_ok());
        assert!(
            s.rate_limit(a, t0 + PAIR_WINDOW + Duration::from_secs(1))
                .is_ok()
        );
    }

    #[test]
    fn qr_renders() {
        let s = state();
        let c = s.new_code(Instant::now());
        let svg = qr_svg(&c);
        assert!(svg.starts_with("<?xml") || svg.contains("<svg"));
        let m = qr_matrix(&c);
        assert!(m.width >= 21 && m.modules.len() == m.width * m.width);
        assert!(m.dark(0, 0));
    }
}
