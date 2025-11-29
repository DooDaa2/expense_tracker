use rusqlite::{params, Connection, Result};
use crate::db::models::User;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash};
use rand::rngs::OsRng;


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
        
        let salt = SaltString::generate(&mut OsRng); 

        let argon2 = Argon2::default();
        let password_hash = argon2.hash_password(password.as_bytes(), &salt).unwrap().to_string();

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

    pub fn login(&self, username :&str, password: &str) -> Result<Option<i32>> {
        let mut stmt = self.conn.prepare(
            "Select id, password_hash FROM users WHERE username = ?1"
        )?;

        let result = stmt.query_row([username], |row|{
            let id: i32 = row.get(0)?;
            let stored_hash: String = row.get(1)?;
            Ok((id, stored_hash))
        });

        match result {
            Ok((id, stored_hash)) => {

                let parsed_hash = PasswordHash::new(&stored_hash).unwrap();
                let argon2 = Argon2::default();
                if argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok() {
                    Ok(Some(id))
                } else {
                    Ok(None)
                }
            }
            Err(_) => Ok(None),
        }
    }

    pub fn get_user (&self, user_id: i32) -> Result<Option<User>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, username, email FROM users WHERE id = ?1"
        )?;

        let result = stmt.query_row([user_id], |row| {
            Ok(User {
                id: Some(row.get(0)?),
                username: row.get(1)?,
                email: row.get(2)?,
                password_hash: row.get(3)?,
            })
        });

        match result {
            Ok(user) => Ok(Some(user)),
            Err(_) => Ok(None),
        }
    }


}