use crate::db::models::Category;
use crate::db::models::Expense;
use crate::db::operations::user_operations::UserDB;
use crate::db::operations::expense_operations::ExpenseDB;
use crate::db::operations::finance_operations::FinanceDB;
use crate::services::user_service::{UserService, AuthError};
use crate::services::expense_service::{ExpenseService, ExpenseDTO, ExpenseError};
use crate::services::finance_service::{FinanceService, FinanceSummary, FinanceError};
use rusqlite::Connection;
use std::sync::Arc;

pub struct AppService {
    pub user_service: UserService,
    pub expense_service: ExpenseService,
    pub finance_service: FinanceService,
}

#[allow(dead_code)]
impl AppService {
    pub fn new(conn: Arc<Connection>) -> Self {
        let user_db = Arc::new(UserDB { conn: Arc::clone(&conn) });
        let expense_db = Arc::new(ExpenseDB { conn: Arc::clone(&conn) });
        let finance_db = Arc::new(FinanceDB { conn: Arc::clone(&conn) });

        Self {
            user_service: UserService::new(user_db),
            expense_service: ExpenseService::new(expense_db, Arc::clone(&finance_db)),
            finance_service: FinanceService::new(finance_db),
        }
    }


    pub fn register(&self, username: &str, email: &str, password: &str) -> Result<(), AuthError> {
        self.user_service.register(username, email, password)
    }

    pub fn login(&self, username: &str, password: &str) -> Result<i32, AuthError> {
        let user_id = self.user_service.login(username, password)?;
        self.finance_service.init_finance(user_id)
            .map_err(|e| AuthError::DatabaseError(e.to_string()))?;
        Ok(user_id)
    }


    pub fn add_expense(
        &self,
        user_id: i32,
        amount: f64,
        category: Category,
        store_name: String,
        description: String,
    ) -> Result<(), ExpenseError> {
        self.expense_service.add_expense(user_id, amount, category, store_name, description)
    }

    pub fn list_expenses(&self, user_id: i32) -> Result<Vec<ExpenseDTO>, ExpenseError> {
        self.expense_service.list_expenses(user_id)
    }


    pub fn get_monthly_report(
        &self,
        user_id: i32,
        month: i32,
        year: i32,
    ) -> Result<Vec<ExpenseDTO>, ExpenseError> {
        self.expense_service.get_monthly_report(user_id, month, year)
    }
    
    pub fn get_yearly_report(
        &self,
        user_id: i32,
        year: i32,
    ) -> Result<Vec<ExpenseDTO>, ExpenseError> {
        self.expense_service.get_yearly_report(user_id, year)
    }


    pub fn get_category_summary(&self, user_id: i32) -> Result<Vec<(String, f64)>, ExpenseError> {
        self.expense_service.get_summary_by_category(user_id)
    }


    pub fn add_money(&self, user_id: i32, amount: f64) -> Result<(), FinanceError> {
        self.finance_service.add_money(user_id, amount)
    }

    pub fn get_balance(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_service.get_balance(user_id)
    }

    pub fn set_budget(&self, user_id: i32, budget: f64) -> Result<(), FinanceError> {
        self.finance_service.set_budget(user_id, budget)
    }

    pub fn get_budget(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_service.get_budget(user_id)
    }

    pub fn get_budget_left(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_service.get_budget_left(user_id)
    }

    pub fn get_total_expenses(&self, user_id: i32) -> Result<f64, FinanceError> {
        self.finance_service.get_total_expenses(user_id)
    }

    pub fn get_top_spending(&self, user_id: i32) -> Result<Vec<(String, f64)>, FinanceError> {
        self.finance_service.get_top_spending(user_id)
    }

    pub fn get_recent_transactions(
        &self,
        user_id: i32,
        limit: i32,
    ) -> Result<Vec<(i32, i64, f64, String)>, FinanceError> {
        self.finance_service.get_recent_transactions(user_id, limit)
    }

    pub fn get_finance_summary(&self, user_id: i32) -> Result<FinanceSummary, FinanceError> {
        self.finance_service.get_finance_summary(user_id)
    }

    pub fn get_expense_by_id(&self, expense_id: i32) -> Result<Expense, ExpenseError> {
    self.expense_service.get_expense_by_id(expense_id)
}
pub fn get_monthly_report_raw(
    &self,
    user_id: i32,
    month: i32,
    year: i32,
) -> Result<Vec<Expense>, ExpenseError> {
    self.expense_service.get_monthly_report_raw(user_id, month, year)
}

pub fn get_yearly_report_raw(
    &self,
    user_id: i32,
    year: i32,
) -> Result<Vec<Expense>, ExpenseError> {
    self.expense_service.get_yearly_report_raw(user_id, year)
}
}