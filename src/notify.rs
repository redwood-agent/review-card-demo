use crate::session::Session;

pub fn send_reauth_notifications(sessions: &[Session]) {
    for session in sessions {
        send_reauth_message(session);
    }
}
