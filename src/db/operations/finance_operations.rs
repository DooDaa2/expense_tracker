use rusqlite::{params, Connection, Result};
use std::sync::Arc;

pub struct FinanceDB {
    pub conn: Arc<Connection>,
}

impl FinanceDB {
    pub fn init_finance(&self, user_id: i32) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO finance (user_id, balance, budget)
             VALUES (?1, 0, 0)",
            [user_id],
        )?;
        Ok(())
    }

    pub fn get_balance(&self, user_id: i32) -> Result<f64> {
        self.conn.query_row(
            "SELECT balance FROM finance WHERE user_id = ?1",
            [user_id],
            |row| row.get(0),
        )
    }

    pub fn add_money(&self, user_id: i32, amount: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE finance SET balance = balance + ?1 WHERE user_id = ?2",
            params![amount, user_id],
        )?;
        Ok(())
    }

    pub fn set_budget(&self, user_id: i32, budget: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE finance SET budget = ?1 WHERE user_id = ?2",
            params![budget, user_id],
        )?;
        Ok(())
    }

    pub fn get_budget(&self, user_id: i32) -> Result<f64> {
        self.conn.query_row(
            "SELECT budget FROM finance WHERE user_id = ?1",
            [user_id],
            |row| row.get(0),
        )
    }

     fn start_of_current_month() -> i64 {
        use chrono::{Datelike, Local, TimeZone};

        let now = Local::now();
        Local
            .with_ymd_and_hms(now.year(), now.month(), 1, 0, 0, 0)
            .unwrap()
            .timestamp()
    }

    pub fn budget_left(&self, user_id: i32) -> Result<f64> {
        let budget: f64 = self.get_budget(user_id)?;

        if budget <= 0.0 {
            return Ok(0.0);
        }

        let month_start = Self::start_of_current_month();

        let spent: f64 = self.conn.query_row(
            "
            SELECT COALESCE(SUM(amount), 0)
            FROM expenses
            WHERE user_id = ?1
            AND amount > 0
            AND category != 'Income'
            AND timestamp >= ?2
            ",
            rusqlite::params![user_id, month_start],
            |row| row.get(0),
        )?;


        Ok(budget - spent)
    }

    pub fn total_expenses(&self, user_id: i32) -> Result<f64> {
        let month_start = Self::start_of_current_month();

        self.conn.query_row(
            "
            SELECT COALESCE(SUM(amount), 0)
            FROM expenses
            WHERE user_id = ?1
            AND amount > 0
            AND category != 'Income'
            AND timestamp >= ?2
            ",
            rusqlite::params![user_id, month_start],
            |row| row.get(0),
        )

    }

    pub fn top_spending(&self, user_id: i32) -> Result<Vec<(String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT category, SUM(amount) as total
             FROM expenses
             WHERE user_id = ?1
             AND category != 'Income'
             GROUP BY category
             ORDER BY total DESC
             LIMIT 5",
        )?;

        let rows = stmt.query_map([user_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;

        Ok(rows.filter_map(Result::ok).collect())
    }


    pub fn recent_transactions(&self, user_id: i32, limit: i32) -> Result<Vec<(i32, i64, f64, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, timestamp, amount, category
             FROM expenses
             WHERE user_id = ?1
             ORDER BY timestamp DESC
             LIMIT ?2",
        )?;

        let rows = stmt.query_map(params![user_id, limit], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;

        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn insert_income_transaction(
        &self,
        user_id: i32,
        amount: f64,
        category: &str,
    ) -> Result<()> {
        self.conn.execute(
            "
            INSERT INTO expenses (user_id, amount, category, store_name, description, timestamp)
            VALUES (?1, ?2, ?3, 'Wallet', 'Balance added', strftime('%s','now'))
            ",
            rusqlite::params![user_id, amount, category],
        )?;
        Ok(())
    }

   

}