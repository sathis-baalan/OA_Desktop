use crate::connection::{Database, DatabaseError, DatabaseResult};
use rusqlite::{Connection, OptionalExtension};

fn table_columns(connection: &Connection, pragma: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = connection.prepare(pragma)?;
    let columns = statement.query_map([], |row| row.get(1))?;
    columns.collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DatabaseStatus {
    pub integrity_ok: bool,
    pub schema_ok: bool,
    pub has_primary_user: bool,
}

impl Database {
    pub fn status(&self) -> DatabaseResult<DatabaseStatus> {
        let integrity: String = self
            .connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        let version: i64 = self
            .connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        let users_table: Option<String> = self
            .connection
            .query_row(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'users'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let history_table: Option<String> = self
            .connection
            .query_row(
                "SELECT name FROM sqlite_master
                 WHERE type = 'table' AND name = 'login_history'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let user_columns = table_columns(&self.connection, "PRAGMA table_info(users)")?;
        let history_columns = table_columns(&self.connection, "PRAGMA table_info(login_history)")?;

        let user_schema_ok = [
            "user_id",
            "username",
            "password_hash",
            "passcode_hash",
            "role",
            "is_active",
            "created_at",
            "updated_at",
            "last_login_at",
        ]
        .iter()
        .all(|column| user_columns.iter().any(|actual| actual == column));
        let history_schema_ok = ["login_id", "user_id", "logged_in_at"]
            .iter()
            .all(|column| history_columns.iter().any(|actual| actual == column));
        let schema_ok = version == 1
            && users_table.is_some()
            && history_table.is_some()
            && user_schema_ok
            && history_schema_ok;
        let has_primary_user = if schema_ok {
            self.connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM users WHERE role = 'Admin')",
                [],
                |row| row.get::<_, bool>(0),
            )?
        } else {
            false
        };

        if integrity != "ok" {
            return Err(DatabaseError::InvalidDatabase(
                "SQLite integrity check reported database damage".to_owned(),
            ));
        }

        Ok(DatabaseStatus {
            integrity_ok: true,
            schema_ok,
            has_primary_user,
        })
    }
}
