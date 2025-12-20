// use eframe::egui;
// use egui_extras::{TableBuilder, Column};
// use chrono::Local;

// use crate::db::models::Expense;
// use crate::db::operations::expense_operations::ExpenseDB;
// use crate::db::operations::user_operations::UserDB;
// use crate::export::csv_export::{export_all_csv, export_all_txt};

// pub struct ExpenseApp {
//     pub expense_db: ExpenseDB,
//     pub user_db: UserDB,
//     pub current_user_id: Option<i32>,
//     pub current_username: Option<String>,

//     pub amount_input: String,
//     pub category_input: String,
//     pub store_name_input: String,
//     pub description_input: String,
//     pub date_input: String,
// }

// impl ExpenseApp {
//     pub fn new_with_dbs(expense_db: ExpenseDB, user_db: UserDB) -> Self {
//         Self {
//             expense_db,
//             user_db,
//             current_user_id: Some(1),      // mock for first test
//             current_username: Some("user".into()),

//             amount_input: "".into(),
//             category_input: "".into(),
//             store_name_input: "".into(),
//             description_input: "".into(),
//             date_input: Local::now().format("%Y-%m-%d").to_string(),
//         }
//     }
// }

// impl eframe::App for ExpenseApp {
//     fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
//         egui::CentralPanel::default().show(ctx, |ui| {
//             ui.heading("💰 Expense Tracker");
//             ui.separator();

//             if let (Some(user_id), Some(username)) = (self.current_user_id, &self.current_username) {
//                ui.heading("➕ Add Expense");
//                 ui.horizontal(|ui| { ui.label("Amount:"); ui.text_edit_singleline(&mut self.amount_input); });
//                 ui.horizontal(|ui| { ui.label("Category:"); ui.text_edit_singleline(&mut self.category_input); });
//                 ui.horizontal(|ui| { ui.label("Store:"); ui.text_edit_singleline(&mut self.store_name_input); });
//                 ui.horizontal(|ui| { ui.label("Description:"); ui.text_edit_singleline(&mut self.description_input); });

//                 if ui.button("✅ Add").clicked() {
//                     let exp = Expense {
//                         id: None,
//                         user_id,
//                         amount: self.amount_input.parse::<f64>().unwrap_or(0.0),
//                         category: self.category_input.clone(),
//                         store_name: self.store_name_input.clone(),
//                         description: self.description_input.clone(),
//                         timestamp: Local::now().timestamp(),
//                     };
//                     let _ = self.expense_db.add_expense(&exp);
//                 }

//                 ui.separator();
//                 ui.heading("📋 Your Expenses");

//                 let expenses = self.expense_db.list_expenses(user_id).unwrap_or(vec![]);

//                 // ==== Table ====
//                 TableBuilder::new(ui)
//                     .column(Column::auto())
//                     .column(Column::auto())
//                     .column(Column::auto())
//                     .column(Column::remainder())
//                     .column(Column::auto())
//                     .header(22.0, |mut header| {
//                         header.col(|ui| { ui.heading("ID"); });
//                         header.col(|ui| { ui.heading("Amount"); });
//                         header.col(|ui| { ui.heading("Category"); });
//                         header.col(|ui| { ui.heading("Description"); });
//                         header.col(|ui| { ui.heading("Action"); });
//                     })
//                     .body(|mut body| {
//                         for e in &expenses {
//                             body.row(20.0, |mut row| {
//                                 row.col(|ui| { ui.label(e.id.unwrap_or(0).to_string()); });
//                                 row.col(|ui| { ui.label(format!("${:.2}", e.amount)); });
//                                 row.col(|ui| { ui.label(&e.category); });
//                                 row.col(|ui| { ui.label(&e.description); });
//                                 row.col(|ui| {
//                                     if ui.button("🗑 Delete").clicked() {
//                                         let _ = self.expense_db.delete_expense(e.id.unwrap_or(0));
//                                     }
//                                 });
//                             });
//                         }
//                     });

//                 // ==== Export ====
//                 ui.separator();
//                 ui.heading("📁 Export");

//                 if ui.button("Export CSV").clicked() {
//                     export_all_csv(expenses.clone(), username);
//                 }
//                 if ui.button("Export TXT").clicked() {
//                     export_all_txt(expenses.clone(), username);
//                 }
//             } else {
//                 ui.label("⚠ Please login to start tracking.");
//             }
//         });

//         // ==== Footer ====
//         egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
//             ui.horizontal(|ui| {
//                 ui.label("✅ UI + DB connected");
//             });
//         });
//     }
// }
