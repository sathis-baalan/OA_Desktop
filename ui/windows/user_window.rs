use argon2::Argon2;
use argon2::password_hash::{
    Error as PasswordHashError, PasswordHasher, SaltString, rand_core::OsRng,
};

#[derive(Debug)]
pub enum RegistrationError {
    Username,
    Password,
    Passcode,
    PasswordHash(PasswordHashError),
}

impl std::fmt::Display for RegistrationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Username => formatter.write_str(
                "Username must be 4-20 characters and contain only letters, numbers, or underscores.",
            ),
            Self::Password => formatter.write_str(
                "Password must be at least 12 characters and include uppercase, lowercase, a number, and a symbol.",
            ),
            Self::Passcode => formatter.write_str("Passcode must contain exactly six digits."),
            Self::PasswordHash(error) => write!(formatter, "Could not securely hash credentials: {error}"),
        }
    }
}

impl std::error::Error for RegistrationError {}

#[derive(Debug)]
pub struct ValidatedRegistration {
    pub username: String,
    pub password: String,
    pub passcode: String,
}

pub fn validate_registration(
    username: &str,
    password: &str,
    passcode: &str,
) -> Result<ValidatedRegistration, RegistrationError> {
    let username = username.trim();
    if !username_is_valid(username) {
        return Err(RegistrationError::Username);
    }

    if !password_is_strong(password) {
        return Err(RegistrationError::Password);
    }

    if passcode.len() != 6 || !passcode.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(RegistrationError::Passcode);
    }

    Ok(ValidatedRegistration {
        username: username.to_owned(),
        password: password.to_owned(),
        passcode: passcode.to_owned(),
    })
}

pub fn username_is_valid(username: &str) -> bool {
    let username = username.trim();
    (4..=20).contains(&username.chars().count())
        && username
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}

pub fn password_is_strong(password: &str) -> bool {
    password.chars().count() >= 12
        && password.chars().any(char::is_uppercase)
        && password.chars().any(char::is_lowercase)
        && password.chars().any(|character| character.is_ascii_digit())
        && password
            .chars()
            .any(|character| !character.is_alphanumeric())
}

pub fn hash_credentials(
    password: &str,
    passcode: &str,
) -> Result<(String, String), RegistrationError> {
    let password_hash = hash_secret(password)?;
    let passcode_hash = hash_secret(passcode)?;
    Ok((password_hash, passcode_hash))
}

fn hash_secret(secret: &str) -> Result<String, RegistrationError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(secret.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(RegistrationError::PasswordHash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_valid_usernames_and_requires_all_credential_rules() {
        let registration = validate_registration("  admin_user ", "StrongPassword9!", "123456")
            .expect("valid registration should pass");
        assert_eq!(registration.username, "admin_user");
        assert_eq!(registration.passcode, "123456");
    }

    #[test]
    fn rejects_invalid_usernames_passwords_and_passcodes() {
        assert!(matches!(
            validate_registration("bad name", "StrongPassword9!", "123456"),
            Err(RegistrationError::Username)
        ));
        assert!(matches!(
            validate_registration("admin_user", "weak", "123456"),
            Err(RegistrationError::Password)
        ));
        assert!(matches!(
            validate_registration("admin_user", "StrongPassword9!", "12x456"),
            Err(RegistrationError::Passcode)
        ));
    }

    #[test]
    fn password_and_passcode_receive_independent_salts() {
        let (password_hash, passcode_hash) =
            hash_credentials("StrongPassword9!", "123456").expect("hashing should succeed");
        assert_ne!(password_hash, passcode_hash);
        assert!(password_hash.starts_with("$argon2id$"));
        assert!(passcode_hash.starts_with("$argon2id$"));
    }
}
