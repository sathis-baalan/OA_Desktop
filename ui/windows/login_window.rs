use crate::dashboard_window::{UserSession, create_session};
use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordVerifier};
use oa_database::{Database, DatabaseError, database_file_path};
use std::path::Path;

#[derive(Debug)]
pub enum LoginError {
    InvalidCredentials,
    InvalidStoredCredentials,
    Database(DatabaseError),
}

impl std::fmt::Display for LoginError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCredentials | Self::InvalidStoredCredentials => {
                formatter.write_str("Invalid username, password, or passcode.")
            }
            Self::Database(error) => write!(formatter, "{error}"),
        }
    }
}

impl From<DatabaseError> for LoginError {
    fn from(error: DatabaseError) -> Self {
        Self::Database(error)
    }
}

pub fn authenticate(
    database_directory: &Path,
    username: &str,
    password: &str,
    passcode: &str,
    demo_mode: bool,
) -> Result<UserSession, LoginError> {
    let path = database_file_path(database_directory);
    let mut database = Database::open(&path)?;
    let status = database.status()?;
    if !status.schema_ok || !status.has_primary_user {
        return Err(LoginError::Database(DatabaseError::InvalidDatabase(
            "database verification failed".to_owned(),
        )));
    }
    let record = database
        .authentication_record(username.trim())?
        .filter(|record| record.is_active)
        .ok_or(LoginError::InvalidCredentials)?;

    verify_secret(password, &record.password_hash)?;
    verify_secret(passcode, &record.passcode_hash)?;

    let user = database.record_successful_login(record.user.user_id)?;
    Ok(create_session(user, demo_mode))
}

pub fn latest_demo_session(database_directory: &Path) -> Result<UserSession, LoginError> {
    let path = database_file_path(database_directory);
    let database = Database::open(&path)?;
    let status = database.status()?;
    if !status.integrity_ok || !status.schema_ok || !status.has_primary_user {
        return Err(LoginError::Database(DatabaseError::InvalidDatabase(
            "database verification failed; demo access is unavailable".to_owned(),
        )));
    }

    let user = database
        .latest_login_user()?
        .ok_or(LoginError::InvalidCredentials)?;
    Ok(create_session(user, true))
}

fn verify_secret(secret: &str, encoded_hash: &str) -> Result<(), LoginError> {
    let parsed_hash =
        PasswordHash::new(encoded_hash).map_err(|_| LoginError::InvalidStoredCredentials)?;
    Argon2::default()
        .verify_password(secret.as_bytes(), &parsed_hash)
        .map_err(|_| LoginError::InvalidCredentials)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oa_database::Database;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("oa-login-test-{}-{unique}", std::process::id()))
    }

    #[test]
    fn login_records_only_valid_credentials_and_enables_verified_demo_session() {
        let directory = temporary_directory();
        let registration =
            crate::user_window::validate_registration("admin_user", "StrongPassword9!", "123456")
                .expect("registration credentials should be valid");
        let (password_hash, passcode_hash) =
            crate::user_window::hash_credentials(&registration.password, &registration.passcode)
                .expect("credentials should be hashed");
        Database::create_initial_admin(
            &directory,
            &registration.username,
            &password_hash,
            &passcode_hash,
        )
        .expect("database and admin should be created");

        assert!(matches!(
            latest_demo_session(&directory),
            Err(LoginError::InvalidCredentials)
        ));
        let session = authenticate(
            &directory,
            "admin_user",
            "StrongPassword9!",
            "123456",
            false,
        )
        .expect("valid credentials should authenticate");
        assert_eq!(session.username, "admin_user");
        assert!(!session.demo_mode);
        assert!(matches!(
            authenticate(&directory, "admin_user", "wrong-password", "123456", false),
            Err(LoginError::InvalidCredentials)
        ));

        let demo_session =
            latest_demo_session(&directory).expect("successful login should enable demo");
        assert_eq!(demo_session.username, "admin_user");
        assert!(demo_session.demo_mode);
        fs::remove_dir_all(directory).expect("temporary database should be removed");
    }
}
