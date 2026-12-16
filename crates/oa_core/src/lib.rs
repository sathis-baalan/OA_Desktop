#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserSession {
    pub user_id: i64,
    pub username: String,
    pub role: String,
    pub demo_mode: bool,
}

impl UserSession {
    pub fn new(user_id: i64, username: String, role: String, demo_mode: bool) -> Self {
        Self {
            user_id,
            username,
            role,
            demo_mode,
        }
    }
}
