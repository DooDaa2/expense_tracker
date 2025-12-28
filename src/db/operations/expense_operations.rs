use rusqlite::{params, Connection, Result};
use crate::db::models::{Category, Expense};

use std::str::FromStr;
use std::sync::Arc;

pub struct ExpenseDB {
    pub conn: Arc<Connection>,
}

#[allow(dead_code)]
impl ExpenseDB {

    pub fn add_expense(&self, expense: &Expense) -> Result<()> {
        self.conn.execute(
            "INSERT INTO expenses (user_id, amount, category, store_name, description, timestamp) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                expense.user_id,
                expense.amount,
                expense.category.to_string(),
                expense.store_name,
                expense.description,
                expense.timestamp
            ],
        )?;
        Ok(())
    }

    pub fn update_budget_after_expense(&self, user_id: i32, amount: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE finance SET balance = balance - ?1 WHERE user_id = ?2",
            params![amount, user_id],
        )?;
        Ok(())
    }

    pub fn list_expenses(&self, user_id: i32) -> Result<Vec<Expense>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, user_id, amount, category, store_name, description, timestamp 
            FROM expenses 
            WHERE user_id = ?1
            ORDER BY timestamp DESC",
        )?;
        
        let rows = stmt.query_map(params![user_id], |row| {
            Ok(Expense {
                id: row.get(0)?,
                user_id: row.get(1)?,
                amount: row.get(2)?,
                category: Category::from_str(row.get::<_, String>(3)?.as_str()).unwrap(),
                store_name: row.get(4)?,
                description: row.get(5)?,
                timestamp: row.get(6)?,
            })
        })?;

        Ok(rows.filter_map(|x| x.ok()).collect())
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
        .and_utc()
        .timestamp();

    let end_timestamp = if month == 12 {
        chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(year, (month + 1) as u32, 1)
    }
    .unwrap()
    .and_hms_opt(0, 0, 0)
    .unwrap()
    .and_utc()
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
            category: Category::from_str(row.get::<_, String>(3)?.as_str()).unwrap(),
            store_name: row.get(4)?,
            description: row.get(5)?,
            timestamp: row.get(6)?,
        })
    })?;

    Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn yearly_report(&self, user_id: i32, year: i32) -> Result<Vec<Expense>> {
    let start_timestamp = chrono::NaiveDate::from_ymd_opt(year, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp();

    let end_timestamp = chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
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
            category: Category::from_str(row.get::<_, String>(3)?.as_str()).unwrap(),
            store_name: row.get(4)?,
            description: row.get(5)?,
            timestamp: row.get(6)?,
        })
    })?;

    Ok(rows.filter_map(Result::ok).collect())
}

pub fn get_expense_by_id(&self, id: i32) -> Result<Expense> {
    self.conn.query_row(
        "SELECT id, user_id, amount, category, store_name, description, timestamp
         FROM expenses WHERE id = ?1",
        [id],
        |row| Ok(Expense {
            id: Some(row.get(0)?),
            user_id: row.get(1)?,
            amount: row.get(2)?,
            category: Category::from_str(&row.get::<_, String>(3)?).unwrap(),
            store_name: row.get::<_, Option<String>>(4)?,
            description: row.get::<_, Option<String>>(5)?,
            timestamp: row.get(6)?,
        }),
    )
}
pub fn monthly_report_raw(
    &self,
    user_id: i32,
    month: i32,
    year: i32,
) -> Result<Vec<Expense>> {
    self.monthly_report(user_id, month, year)
}

pub fn yearly_report_raw(
    &self,
    user_id: i32,
    year: i32,
) -> Result<Vec<Expense>> {
    self.yearly_report(user_id, year)
}

}