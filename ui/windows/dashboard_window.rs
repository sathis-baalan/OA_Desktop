pub use oa_core::UserSession;

pub fn create_session(user: oa_database::UserRecord, demo_mode: bool) -> UserSession {
    UserSession::new(user.user_id, user.username, user.role, demo_mode)
}
