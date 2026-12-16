use oa_database::{Database, DatabaseResult};
use std::path::Path;

pub fn create_initial_admin(
    directory: &Path,
    username: &str,
    password_hash: &str,
    passcode_hash: &str,
) -> DatabaseResult<()> {
    Database::create_initial_admin(directory, username, password_hash, passcode_hash)
}
