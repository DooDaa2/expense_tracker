mod db;
mod ui;
mod export; 

use crate::db::*;
use crate::operations::expense_operations::ExpenseDB;
use crate::operations::user_operations::UserDB;
use crate::ui::*;
use crate::export::*;

use eframe::NativeOptions;
use eframe::egui::Vec2;


fn main() {
    let expense_db = ExpenseDB::new("expense.db").expect("Failed to open expense DB");
    let user_db = UserDB::new("users.db").expect("Failed to open user DB");

    let mut options = NativeOptions::default();
    options.viewport.inner_size = Some(Vec2::new(800.0, 600.0));

    eframe::run_native(
        "Expense Tracker",
        options,
        Box::new(move |_cc| Box::new(ExpenseApp::new_with_dbs(expense_db, user_db))),
    )
    .unwrap();
}
