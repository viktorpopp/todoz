use std::env;
use thiserror::Error;

// re-exports
pub use rusqlite::Error as RusqliteError;

#[derive(Error, Debug)]
pub enum TodozError {
    #[error("{0} environment variable is not set")]
    MissingEnvironmentVariable(String),
    #[error("{0}")]
    DatabaseError(#[from] RusqliteError),
}

pub struct Connection {
    pub db: rusqlite::Connection,
}

impl Connection {
    pub fn open() -> Result<Self, TodozError> {
        let data_home = match env::var("XDG_DATA_HOME") {
            Ok(val) => val,
            Err(_) => {
                let home = env::var("HOME")
                    .map_err(|_| TodozError::MissingEnvironmentVariable("HOME".to_string()))?;
                format!("{}/.local/share", home)
            }
        };

        let db = rusqlite::Connection::open(format!("{}/todoz/todoz.db", data_home))
            .map_err(TodozError::DatabaseError)?;

        db.execute(
            "
            CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY,
                description TEXT NOT NULL,
                completed BOOLEAN NOT NULL DEFAULT 0,
                list INTEGER NOT NULL
            );
            ",
            (),
        )?;

        db.pragma_update(None, "locking_mode", "EXCLUSIVE")?;

        Ok(Self { db })
    }
}
