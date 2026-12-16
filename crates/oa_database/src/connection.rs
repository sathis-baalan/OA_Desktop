use crate::schema;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

const DATABASE_FILENAME: &str = "oa_desktop.sqlite3";

pub type DatabaseResult<T> = Result<T, DatabaseError>;

#[derive(Debug)]
pub enum DatabaseError {
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
    AlreadyExists,
    InvalidDatabase(String),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "database file operation failed: {error}"),
            Self::Sqlite(error) => write!(f, "database operation failed: {error}"),
            Self::AlreadyExists => write!(f, "database already exists"),
            Self::InvalidDatabase(message) => f.write_str(message),
        }
    }
}

impl Error for DatabaseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Sqlite(error) => Some(error),
            Self::AlreadyExists | Self::InvalidDatabase(_) => None,
        }
    }
}

impl From<std::io::Error> for DatabaseError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

#[derive(Clone, Debug)]
pub struct UserRecord {
    pub user_id: i64,
    pub username: String,
    pub role: String,
}

#[derive(Clone, Debug)]
pub struct AuthenticationRecord {
    pub user: UserRecord,
    pub password_hash: String,
    pub passcode_hash: String,
    pub is_active: bool,
}

pub struct Database {
    pub(crate) connection: Connection,
}

pub fn database_file_path(directory: &Path) -> PathBuf {
    directory.join(DATABASE_FILENAME)
}

impl Database {
    pub fn open(path: &Path) -> DatabaseResult<Self> {
        let connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        Ok(Self { connection })
    }

    pub fn create_initial_admin(
        directory: &Path,
        username: &str,
        password_hash: &str,
        passcode_hash: &str,
    ) -> DatabaseResult<()> {
        fs::create_dir_all(directory)?;
        let database_path = database_file_path(directory);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&database_path)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    DatabaseError::AlreadyExists
                } else {
                    DatabaseError::Io(error)
                }
            })?;
        drop(file);

        let initialize_result = (|| {
            let mut connection = Connection::open(&database_path)?;
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            schema::create_schema(&transaction)?;
            transaction.execute(
                "INSERT INTO users (username, password_hash, passcode_hash, role)
                 VALUES (?1, ?2, ?3, 'Admin')",
                params![username, password_hash, passcode_hash],
            )?;
            transaction.commit()?;
            Ok::<(), DatabaseError>(())
        })();

        if initialize_result.is_err() {
            fs::remove_file(&database_path)?;
        }

        initialize_result
    }

    pub fn authentication_record(
        &self,
        username: &str,
    ) -> DatabaseResult<Option<AuthenticationRecord>> {
        self.connection
            .query_row(
                "SELECT user_id, username, role, password_hash, passcode_hash, is_active
                 FROM users
                 WHERE username = ?1 COLLATE NOCASE",
                [username],
                |row| {
                    Ok(AuthenticationRecord {
                        user: UserRecord {
                            user_id: row.get(0)?,
                            username: row.get(1)?,
                            role: row.get(2)?,
                        },
                        password_hash: row.get(3)?,
                        passcode_hash: row.get(4)?,
                        is_active: row.get::<_, i64>(5)? == 1,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    pub fn record_successful_login(&mut self, user_id: i64) -> DatabaseResult<UserRecord> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = transaction.execute(
            "UPDATE users SET last_login_at = CURRENT_TIMESTAMP,
                 updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?1 AND is_active = 1",
            [user_id],
        )?;
        if changed != 1 {
            return Err(DatabaseError::InvalidDatabase(
                "the selected user is no longer active".to_owned(),
            ));
        }

        transaction.execute("INSERT INTO login_history (user_id) VALUES (?1)", [user_id])?;
        let user = transaction.query_row(
            "SELECT user_id, username, role FROM users WHERE user_id = ?1",
            [user_id],
            |row| {
                Ok(UserRecord {
                    user_id: row.get(0)?,
                    username: row.get(1)?,
                    role: row.get(2)?,
                })
            },
        )?;
        transaction.commit()?;
        Ok(user)
    }

    pub fn latest_login_user(&self) -> DatabaseResult<Option<UserRecord>> {
        self.connection
            .query_row(
                "SELECT users.user_id, users.username, users.role
                 FROM login_history
                 INNER JOIN users ON users.user_id = login_history.user_id
                 WHERE users.is_active = 1
                 ORDER BY login_history.login_id DESC
                 LIMIT 1",
                [],
                |row| {
                    Ok(UserRecord {
                        user_id: row.get(0)?,
                        username: row.get(1)?,
                        role: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("oa-database-test-{}-{unique}", std::process::id()))
    }

    #[test]
    fn initial_admin_creation_is_atomic_and_refuses_existing_database() {
        let directory = temporary_directory();
        Database::create_initial_admin(&directory, "admin_user", "password-hash", "passcode-hash")
            .expect("first admin should be created");

        let existing_path = database_file_path(&directory);
        assert!(matches!(
            Database::create_initial_admin(
                &directory,
                "other_admin",
                "another-password-hash",
                "another-passcode-hash"
            ),
            Err(DatabaseError::AlreadyExists)
        ));

        let database = Database::open(&existing_path).expect("database should open");
        let status = database.status().expect("database should be valid");
        assert!(status.integrity_ok);
        assert!(status.schema_ok);
        assert!(status.has_primary_user);
        assert_eq!(
            database
                .authentication_record("ADMIN_USER")
                .expect("user query should work")
                .expect("initial admin should exist")
                .user
                .username,
            "admin_user"
        );
        drop(database);
        fs::remove_dir_all(directory).expect("temporary database should be removed");
    }

    #[test]
    fn successful_login_is_recorded_for_demo_session_lookup() {
        let directory = temporary_directory();
        Database::create_initial_admin(&directory, "admin_user", "password-hash", "passcode-hash")
            .expect("first admin should be created");

        let database_path = database_file_path(&directory);
        let mut database = Database::open(&database_path).expect("database should open");
        let admin_id = database
            .authentication_record("admin_user")
            .expect("user query should work")
            .expect("initial admin should exist")
            .user
            .user_id;
        database
            .record_successful_login(admin_id)
            .expect("successful login should be recorded");
        assert_eq!(
            database
                .latest_login_user()
                .expect("login history query should work")
                .expect("latest login should exist")
                .username,
            "admin_user"
        );
        drop(database);
        fs::remove_dir_all(directory).expect("temporary database should be removed");
    }
}
