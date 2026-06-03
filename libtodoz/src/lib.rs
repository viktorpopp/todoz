use std::{env, error::Error as StdError, fs::create_dir_all};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("${0} environment variable is not set")]
    MissingEnvironmentVariable(String),
}

pub struct Connection {
    pub db: rusqlite::Connection,
}

impl Connection {
    pub fn open() -> Result<Self, Box<dyn StdError>> {
        let data_home = match env::var("XDG_DATA_HOME") {
            Ok(val) => val,
            Err(_) => {
                let home = env::var("HOME")
                    .map_err(|_| Error::MissingEnvironmentVariable("HOME".to_string()))?;
                format!("{}/.local/share", home)
            }
        };

        create_dir_all(format!("{}/todoz", data_home))?;

        let db = rusqlite::Connection::open(format!("{}/todoz/todoz.db", data_home))?;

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

        db.execute(
            "
            CREATE TABLE IF NOT EXISTS lists (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            );
            ",
            (),
        )?;

        Ok(Self { db })
    }

    pub fn create_list(&self, name: &str) -> rusqlite::Result<()> {
        self.db.execute(
            "
            INSERT OR IGNORE INTO lists (name) VALUES (?1);
            ",
            [name],
        )?;
        Ok(())
    }

    pub fn get_lists(&self) -> rusqlite::Result<Vec<(i32, String)>> {
        Ok(self
            .db
            .prepare("SELECT id, name FROM lists")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(i32, String)>>>()?)
    }

    pub fn add_task(&self, description: &str, list: i32) -> rusqlite::Result<()> {
        self.db.execute(
            "
            INSERT INTO tasks (description, completed, list) VALUES (?1, ?2, ?3)
            ",
            [description, &0.to_string(), &list.to_string()],
        )?;
        Ok(())
    }

    pub fn remove_task(&self, task: i32, _list: i32) -> rusqlite::Result<()> {
        self.db
            .prepare("DELETE FROM tasks WHERE id = ?1")?
            .execute([&task.to_string()])?;
        Ok(())
    }

    pub fn get_tasks(&self) -> rusqlite::Result<Vec<(i32, String, bool, i32)>> {
        Ok(self
            .db
            .prepare("SELECT id, description, completed, list FROM tasks")?
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<rusqlite::Result<Vec<(i32, String, bool, i32)>>>()?)
    }

    pub fn toggle_task(&self, task: i32) -> rusqlite::Result<()> {
        self.db
            .prepare("UPDATE tasks SET completed = NOT completed WHERE id = ?1")?
            .execute([&task.to_string()])?;
        Ok(())
    }
}
