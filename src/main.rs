mod db;
mod ui;
mod export;

use crate::ui::gui::ExpenseApp;
use crate::db::operations::expense_operations::ExpenseDB;
use crate::db::operations::user_operations::UserDB;

use eframe::NativeOptions;
use eframe::egui::Vec2;

fn main() {
    let expense_db = ExpenseDB::new("expense.db").expect("Failed to open expense DB");
    let user_db = UserDB::new("users.db").expect("Failed to open user DB");

    let mut options = NativeOptions::default();
    options.viewport.inner_size = Some(Vec2::new(900.0, 600.0));

    eframe::run_native(
        "Expense Tracker",
        options,
        Box::new(move |_cc| Ok(Box::new(ExpenseApp::new_with_dbs(expense_db, user_db)))),
    ).unwrap();
}
