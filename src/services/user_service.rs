use crate::db::operations::user_operations::UserDB;
use regex::Regex;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum AuthError {
    UsernameTaken,
    InvalidEmail,
    WeakPassword,
    InvalidCredentials,
    DatabaseError(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AuthError::UsernameTaken => write!(f, "Username already exists"),
            AuthError::InvalidEmail => write!(f, "Invalid email format"),
            AuthError::WeakPassword => write!(f, "Password must be at least 8 characters with 1 uppercase, 1 lowercase, and 1 digit"),
            AuthError::InvalidCredentials => write!(f, "Invalid username or password"),
            AuthError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl std::error::Error for AuthError {}

pub struct UserService {
    user_db: Arc<UserDB>,
}

impl UserService {
    pub fn new(user_db: Arc<UserDB>) -> Self {
        Self { user_db }
    }

    fn validate_email(&self, email: &str) -> bool {
        let re = Regex::new(r"^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$").unwrap();
        re.is_match(email)
    }

    fn validate_password(&self, password: &str) -> bool {
    if password.len() < 8 {
        return false;
    }

    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());

    has_lowercase && has_uppercase && has_digit
    }

    pub fn get_user(&self, user_id: i32) -> Result<Option<crate::db::models::User>, AuthError> {
    self.user_db
        .get_user(user_id)
        .map_err(|e| AuthError::DatabaseError(e.to_string()))
}


pub fn register(
    &self,
    username: &str, 
    email: &str,
    password: &str,
) -> Result<(), AuthError> {

    let username = username.trim();
    let email = email.trim();
    let password = password.trim();

    if self.user_db.username_exists(username)
        .map_err(|e| AuthError::DatabaseError(e.to_string()))?
    {
        return Err(AuthError::UsernameTaken);
    }

    if !self.validate_email(email) {
        return Err(AuthError::InvalidEmail);
    }

    if !self.validate_password(password) {
        return Err(AuthError::WeakPassword);
    }

    self.user_db
        .register_user(username, email, password)
        .map_err(|e| AuthError::DatabaseError(e.to_string()))?;

    Ok(())
}


    pub fn login(&self, username: &str, password: &str) -> Result<i32, AuthError> {
    let username = username.trim();
    let password = password.trim();

    match self.user_db.login(username, password) {
        Ok(Some(user_id)) => Ok(user_id),
        Ok(None) => Err(AuthError::InvalidCredentials),
        Err(e) => Err(AuthError::DatabaseError(e.to_string())),
    }
}

}