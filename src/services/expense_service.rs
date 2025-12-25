use crate::db::{models::Category, operations::expense_operations::ExpenseDB, operations::finance_operations::FinanceDB};
use crate::db::models::Expense;
use chrono::{DateTime, Local, Utc};

use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct ExpenseDTO {
    pub id: Option<i32>,
    pub user_id: i32,
    pub amount: f64,
    pub category: String,
    pub store_name: String,
    pub description: String,
    pub timestamp: i64,
    pub formatted_date: String,
}

impl From<Expense> for ExpenseDTO {
    fn from(expense: Expense) -> Self {
         let local: DateTime<Local> =
            DateTime::<Utc>::from_timestamp(expense.timestamp, 0)
                .unwrap()
                .with_timezone(&Local);

        let formatted_date = local.format("%a, %d %b %Y %H:%M:%S").to_string();

        ExpenseDTO {
            id: expense.id,
            user_id: expense.user_id,
            amount: expense.amount,
            category: expense.category.to_string(),
            store_name: expense.store_name.unwrap_or_default(),
            description: expense.description.unwrap_or_default(),
            timestamp: expense.timestamp,
            formatted_date,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ExpenseError {
    InvalidAmount,
    InsufficientFunds,
    DatabaseError(String),
    NotFound,
}

impl std::fmt::Display for ExpenseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ExpenseError::InvalidAmount => write!(f, "Invalid amount"),
            ExpenseError::InsufficientFunds => write!(f, "Insufficient funds"),
            ExpenseError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            ExpenseError::NotFound => write!(f, "Expense not found"),
        }
    }
}

impl std::error::Error for ExpenseError {}

pub struct ExpenseService {
    expense_db: Arc<ExpenseDB>,
    finance_db: Arc<FinanceDB>,
}

impl ExpenseService {
    pub fn new(expense_db: Arc<ExpenseDB>, finance_db: Arc<FinanceDB>) -> Self {
        Self { expense_db, finance_db }
    }

    pub fn available_categories() -> Vec<String> {
    vec![
        Category::Food,
        Category::Transport,
        Category::Entertainment,
        Category::Shopping,
        Category::Bills,
        Category::Health,
        Category::Other,
    ]
    .into_iter()
    .map(|c| c.to_string())
    .collect()
    }


    pub fn add_expense(
        &self,
        user_id: i32,
        amount: f64,
        category: Category,
        store_name: String,
        description: String,
    ) -> Result<(), ExpenseError> {
        if amount <= 0.0 {
            return Err(ExpenseError::InvalidAmount);
        }

        let balance = self
            .finance_db
            .get_balance(user_id)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))?;

        if amount > balance {
            return Err(ExpenseError::InsufficientFunds);
        }

        let expense = Expense {
            id: None,
            user_id,
            amount,
            category,
            store_name: Some(store_name),
            description: Some(description),
            timestamp: Utc::now().timestamp(),
        };

        self.expense_db
            .add_expense(&expense)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))?;

        self.expense_db
            .update_budget_after_expense(user_id, amount)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))?;

        Ok(())
    }


    pub fn list_expenses(&self, user_id: i32) -> Result<Vec<ExpenseDTO>, ExpenseError> {
        let expenses = self
            .expense_db
            .list_expenses(user_id)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))?;

        Ok(expenses.into_iter().map(ExpenseDTO::from).collect())
    }


    pub fn get_monthly_report(
        &self,
        user_id: i32,
        month: i32,
        year: i32,
    ) -> Result<Vec<ExpenseDTO>, ExpenseError> {
        if month < 1 || month > 12 {
            return Err(ExpenseError::DatabaseError("Invalid month".to_string()));
        }

        let expenses = self
            .expense_db
            .monthly_report(user_id, month, year)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))?;

        Ok(expenses.into_iter().map(ExpenseDTO::from).collect())
    }

    pub fn get_yearly_report(
        &self,
        user_id: i32,
        year: i32,
    ) -> Result<Vec<ExpenseDTO>, ExpenseError> {
        let expenses = self
            .expense_db
            .yearly_report(user_id, year)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))?;

        Ok(expenses.into_iter().map(ExpenseDTO::from).collect())
    }

    pub fn get_summary_by_category(
        &self,
        user_id: i32,
    ) -> Result<Vec<(String, f64)>, ExpenseError> {
        self.expense_db
            .summary_by_category(user_id)
            .map_err(|e| ExpenseError::DatabaseError(e.to_string()))
    }

    pub fn get_expense_by_id(&self, expense_id: i32) -> Result<Expense, ExpenseError> {
    self.expense_db
        .get_expense_by_id(expense_id)
        .map_err(|e| ExpenseError::DatabaseError(e.to_string()))
}
 pub fn get_monthly_report_raw(
    &self,
    user_id: i32,
    month: i32,
    year: i32,
) -> Result<Vec<Expense>, ExpenseError> {
    self.expense_db
        .monthly_report(user_id, month, year)
        .map_err(|e| ExpenseError::DatabaseError(e.to_string()))
}

pub fn get_yearly_report_raw(
    &self,
    user_id: i32,
    year: i32,
) -> Result<Vec<Expense>, ExpenseError> {
    self.expense_db
        .yearly_report(user_id, year)
        .map_err(|e| ExpenseError::DatabaseError(e.to_string()))
}   
}