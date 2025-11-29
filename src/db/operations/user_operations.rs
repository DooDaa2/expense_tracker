use rusqlite::{params, Connection, Result};
use crate::db::models::User;
use argon2::{self, Config};

pub struct UserDB {
    pub conn: Connection,
}

impl UserDB {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                username TEXT NOT NULL UNIQUE,
                email TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL
            )",
            [],
        )?;

        Ok(Self { conn })
    }

    pub fn register_user(&self, username: &str, email: &str, password: &str) -> Result<()> {
        let config = Config::default();
        let salt = b"randomsalt"; 
        let password_hash = argon2::hash_encoded(password.as_bytes(), salt, &config).unwrap();

        self.conn.execute(
            "INSERT INTO users (username, email, password_hash) 
             VALUES (?1, ?2, ?3)",
            params![username, email, password_hash],
        )?;
        Ok(())
    }

    pub fn username_exists(&self, username: &str) -> Result<bool> {
        let mut stmt = self.conn.prepare("SELECT COUNT(*) FROM users WHERE username = ?1")?;
        let count: i64 = stmt.query_row(params![username], |row| row.get(0))?;
        Ok(count > 0)
    }

    
}