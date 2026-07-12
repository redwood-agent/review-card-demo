use std::collections::HashSet;

use crate::session::Session;
use crate::transport_kind::TransportKind;

pub fn send_reauth_notifications(sessions: &[Session]) {
    let mut notified_transports = HashSet::new();
    for session in sessions {
        let kind = TransportKind::from_session_id(&session.id);
        if notified_transports.insert(kind) {
            send_reauth_message(session);
        }
    }
}
