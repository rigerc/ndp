//! The live server connection shared by all workers.

use std::sync::{Arc, PoisonError, RwLock};

use ndp_navidrome::Server;

/// A logged-in server.
#[derive(Debug)]
pub struct Session {
    /// The clients for all three APIs.
    pub server: Server,
}

/// The shared slot holding the current session, `None` while disconnected.
pub type SessionSlot = Arc<RwLock<Option<Arc<Session>>>>;

/// The session in `slot`, if any.
pub fn current(slot: &SessionSlot) -> Option<Arc<Session>> {
    slot.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Replaces the session in `slot`.
pub fn replace(slot: &SessionSlot, session: Option<Arc<Session>>) {
    *slot.write().unwrap_or_else(PoisonError::into_inner) = session;
}
