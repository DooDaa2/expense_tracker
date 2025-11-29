#[derive(Debug, Clone)]
pub struct Expense {
    pub id: Option<i32>,
    pub user_id: i32,
    pub amount: f64,
    pub category: String,
    pub store_name: String,
    pub description: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]

pub struct User {
    pub id: Option<i32>,
    pub username: String,
    pub email: String,
    pub password_hash: String,
}




