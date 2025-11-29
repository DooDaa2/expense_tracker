use rusqlite::{params, Connection, Result};
use crate::db::models::Expense;

pub struct ExpenseDB {
    pub conn: Connection,
}

impl ExpenseDB{
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS expenses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL,
                amount REAL NOT NULL,
                category TEXT NOT NULL,
                store_name TEXT,
                description TEXT,
                timestamp INTEGER NOT NULL,
                FOREIGN KEY(user_id) REFERENCES users(id)
            )",
            [],
        )?;

        Ok(Self { conn })
    }

    pub fn add_expense(&self, expense: &Expense) -> Result<()> {
        self.conn.execute(
            "INSERT INTO expenses (user_id, amount, category, store_name, description, timestamp) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                expense.user_id,
                expense.amount,
                expense.category,
                expense.store_name,
                expense.description,
                expense.timestamp
            ],
        )?;
        Ok(())
    }

    pub fn list_expenses(&self, user_id: i32) -> Result<Vec<Expense>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, user_id, amount, category, store_name, description, timestamp 
            FROM expenses WHERE user_id = ?1",
        )?;
        
        let rows = stmt.query_map(params![user_id], |row| {
            Ok(Expense {
                id: row.get(0)?,
                user_id: row.get(1)?,
                amount: row.get(2)?,
                category: row.get(3)?,
                store_name: row.get(4)?,
                description: row.get(5)?,
                timestamp: row.get(6)?,
            })
        })?;

        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn delete_expense(&self, expense_id: i32) -> Result<()> {
        self.conn.execute(
            "DELETE FROM expenses 
            WHERE id = ?1",
            params![expense_id],
        )?;
        Ok(())
    }

    pub fn update_expense(&self, expense: &Expense) -> Result<()> {
        self.conn.execute(
            "UPDATE expenses 
            SET amount = ?1, category = ?2, store_name = ?3, description = ?4, timestamp = ?5 
            WHERE id = ?6 AND user_id = ?7",
            params![
                expense.amount,
                expense.category,
                expense.store_name,
                expense.description,
                expense.timestamp,
                expense.id
            ],
        )?;
        Ok(())
    }

    pub fn summary_by_category(&self, user_id: i32) -> Result<Vec<(String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT category, SUM(amount) 
             FROM expenses WHERE user_id = ?1 
             GROUP BY category",
        )?;
        
        let rows = stmt.query_map(params![user_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;

        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn monthly_report(&self, user_id: i32, month: i32, year: i32) -> Result<Vec<Expense>> {
    let start_timestamp = chrono::NaiveDate::from_ymd_opt(year, month as u32, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .timestamp();

    let end_timestamp = if month == 12 {
        chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(year, (month + 1) as u32, 1)
    }
    .unwrap()
    .and_hms_opt(0, 0, 0)
    .unwrap()
    .timestamp();

    let mut stmt = self.conn.prepare(
        "SELECT id, user_id, amount, category, store_name, description, timestamp 
         FROM expenses 
         WHERE user_id = ?1 
         AND timestamp >= ?2 
         AND timestamp < ?3",
    )?;

    let rows = stmt.query_map(params![user_id, start_timestamp, end_timestamp], |row| {
        Ok(Expense {
            id: row.get(0)?,
            user_id: row.get(1)?,
            amount: row.get(2)?,
            category: row.get(3)?,
            store_name: row.get(4)?,
            description: row.get(5)?,
            timestamp: row.get(6)?,
        })
    })?;

    Ok(rows.filter_map(|x| x.ok()).collect())
    }

}