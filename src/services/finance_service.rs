use crate::db::operations::finance_operations::FinanceDB;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum FinanceError {
    InvalidAmount,
    InsufficientBalance,
    DatabaseError(String),
}

impl std::fmt::Display for FinanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            FinanceError::InvalidAmount => write!(f, "Invalid amount"),
            FinanceError::InsufficientBalance => write!(f, "Insufficient balance"),
            FinanceError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl std::error::Error for FinanceError {}

#[derive(Debug, Clone)]
pub struct FinanceSummary {
    pub balance: f64,
    pub budget: f64,
    pub total_expenses: f64,
    pub budget_left: f64,
    pub budget_percentage_used: f64,
}

pub struct FinanceService {
    finance_db: Arc<FinanceDB>,
}

impl FinanceService {
    pub fn new(finance_db: Arc<FinanceDB>) -> Self {
        Self { finance_db }
    }

    pub fn init_finance(&self, user_id: i32) -> Result<(), FinanceError> {
        self.finance_db
            .init_finance(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn add_money(&self, user_id: i32, amount: f64) -> Result<(), FinanceError> {
        if amount <= 0.0 {
            return Err(FinanceError::InvalidAmount);
        }

        self.finance_db
            .add_money(user_id, amount)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_balance(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_db
            .get_balance(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn set_budget(&self, user_id: i32, budget: f64) -> Result<(), FinanceError> {
        if budget < 0.0 {
            return Err(FinanceError::InvalidAmount);
        }

        self.finance_db
            .set_budget(user_id, budget)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_budget(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_db
            .get_budget(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_budget_left(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_db
            .budget_left(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_total_expenses(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_db
            .total_expenses(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_top_spending(&self, user_id: i32) -> Result<Vec<(String, f64)>, FinanceError> {
        self.finance_db
            .top_spending(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_recent_transactions(
        &self,
        user_id: i32,
        limit: i32,
    ) -> Result<Vec<(i64, f64, String)>, FinanceError> {
        self.finance_db
            .recent_transactions(user_id, limit)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_expenses_by_category(
        &self,
        user_id: i32,
    ) -> Result<Vec<(String, f64)>, FinanceError> {
        self.finance_db
            .expenses_by_category(user_id)
            .map_err(|e| FinanceError::DatabaseError(e.to_string()))
    }

    pub fn get_finance_summary(&self, user_id: i32) -> Result<FinanceSummary, FinanceError> {
        let balance = self.get_balance(user_id)?;
        let budget = self.get_budget(user_id)?;
        let total_expenses = self.get_total_expenses(user_id)?;
        let budget_left = self.get_budget_left(user_id)?;

        let budget_percentage_used = if budget > 0.0 {
            (total_expenses / budget) * 100.0
        } else {
            0.0
        };

        Ok(FinanceSummary {
            balance,
            budget,
            total_expenses,
            budget_left,
            budget_percentage_used,
        })
    }
}