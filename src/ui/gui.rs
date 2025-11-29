use eframe::egui;
use egui_extras::{TableBuilder, Column};
use chrono::{Local, Datelike};

use crate::models::Expense;
use crate::operations::expense_operations::ExpenseDB;
use crate::operations::user_operations::UserDB;

pub struct ExpenseApp {
    expense_db: ExpenseDB,
    user_db: UserDB,
    current_user_id: Option<i32>,
    current_username: Option<String>,

    // UI inputs
    amount_input: String,
    category_input: String,
    store_input: String,
    desc_input: String,
    date_input: String,

    // Login inputs
    username_login: String,
    email_login: String,
    password_login: String,
}

impl ExpenseApp {
    pub fn new_with_dbs(expense_db: ExpenseDB, user_db: UserDB) -> Self {
        Self {
            expense_db,
            user_db,
            current_user_id: None,
            current_username: None,

            amount_input: "".into(),
            category_input: "".into(),
            store_input: "".into(),
            desc_input: "".into(),
            date_input: Local::now().format("%Y-%m-%d").to_string(),

            username_login: "".into(),
            email_login: "".into(),
            password_login: "".into(),
        }
    }
}

impl eframe::App for ExpenseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // LOGIN PANEL
        egui::TopBottomPanel::top("login_panel").show(ctx, |ui| {
            ui.heading("🔐 Login / Register");

            if self.current_username.is_none() {
                ui.horizontal(|ui| {
                    ui.label("Username:");
                    ui.text_edit_singleline(&mut self.username_login);
                });

                ui.horizontal(|ui| {
                    ui.label("Email:");
                    ui.text_edit_singleline(&mut self.email_login);
                });

                ui.horizontal(|ui| {
                    ui.label("Password:");
                    ui.add(egui::TextEdit::singleline(&mut self.password_login).password(true));
                });

                if ui.button("Register & Login").clicked() {
                    if !self.username_login.is_empty() && !self.email_login.is_empty() && !self.password_login.is_empty() {
                        let _ = self.user_db.register_user(&self.username_login, &self.email_login, &self.password_login);
                        // Mock ID assignment until A gives user fetch logic, or you fetch it yourself later
                        self.current_user_id = Some(1);
                        self.current_username = Some(self.username_login.clone());
                        self.username_login.clear();
                        self.email_login.clear();
                        self.password_login.clear();
                    }
                }
            } else {
                ui.label(format!("✅ Logged in as: {}", self.current_username.as_ref().unwrap()));

                if ui.button("Logout").clicked() {
                    self.current_username = None;
                    self.current_user_id = None;
                }
            }
        });

        // MAIN APP PANEL
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.separator();
            ui.heading("💰 Expense Tracker");

            if let (Some(user_id), Some(username)) = (self.current_user_id, &self.current_username) {
                ui.label("Add a new expense:");

                ui.horizontal(|ui| {
                    ui.label("Amount:");
                    ui.text_edit_singleline(&mut self.amount_input);
                });

                ui.horizontal(|ui| {
                    ui.label("Category:");
                    ui.text_edit_singleline(&mut self.category_input);
                });

                ui.horizontal(|ui| {
                    ui.label("Store Name:");
                    ui.text_edit_singleline(&mut self.store_input);
                });

                ui.horizontal(|ui| {
                    ui.label("Description:");
                    ui.text_edit_singleline(&mut self.desc_input);
                });

                ui.horizontal(|ui| {
                    ui.label("Date:");
                    ui.text_edit_singleline(&mut self.date_input);
                });

                if ui.button("➕ Add Expense").clicked() {
                    let amount = self.amount_input.parse::<f64>().unwrap_or(0.0);

                    let expense = Expense {
                        id: None,
                        user_id,
                        amount,
                        category: self.category_input.clone(),
                        store_name: self.store_input.clone(),
                        description: self.desc_input.clone(),
                        timestamp: Local::now().timestamp(),
                    };

                    let _ = self.expense_db.add_expense(&expense);
                    self.amount_input.clear();
                    self.category_input.clear();
                    self.store_input.clear();
                    self.desc_input.clear();
                }

                ui.separator();
                ui.label("📋 Your expenses:");

                let expenses = self.expense_db.list_expenses(user_id).unwrap_or(vec![]);

                // BUILD TABLE
                TableBuilder::new(ui)
                    .column(Column::auto().at_least(30.0))
                    .column(Column::auto().at_least(60.0))
                    .column(Column::auto().at_least(90.0))
                    .column(Column::remainder().at_least(180.0))
                    .column(Column::auto().at_least(50.0))
                    .header(25.0, |mut header| {
                        header.col(|ui| ui.heading("ID"));
                        header.col(|ui| ui.heading("Amount"));
                        header.col(|ui| ui.heading("Category"));
                        header.col(|ui| ui.heading("Description"));
                        header.col(|ui| ui.heading("Action"));
                    })
                    .body(|mut body| {
                        for e in &expenses {
                            body.row(20.0, |mut row| {
                                row.col(|ui| ui.label(e.id.unwrap_or(0).to_string()));
                                row.col(|ui| ui.label(format!("${:.2}", e.amount)));
                                row.col(|ui| ui.label(&e.category));
                                row.col(|ui| ui.label(&e.description));
                                row.col(|ui| {
                                    if ui.button("🗑 Delete").clicked() {
                                        let _ = self.expense_db.delete_expense(e.id.unwrap_or(0));
                                    }
                                });
                            });
                        }
                    });

                ui.separator();

                // EXPORT BUTTONS
                if ui.button("📁 Export CSV").clicked() {
                    crate::csv_export::export::export_all_csv(expenses.clone(), username);
                }

                if ui.button("📁 Export TXT").clicked() {
                    crate::csv_export::export::export_all_txt(expenses.clone(), username);
                }

                // SUMMARY POPUP
                if ui.button("📊 Show Summary by Category").clicked() {
                    if let Ok(summary) = self.expense_db.summary_by_category(user_id) {
                        egui::Window::new("📊 Summary by Category").show(ctx, |ui| {
                            for (cat, total) in &summary {
                                ui.label(format!("{} → ${:.2}", cat, total));
                            }
                        });
                    }
                }

                // MONTHLY REPORT POPUP
                if ui.button("🗓 Monthly Report").clicked() {
                    let month = Local::now().month();
                    let year = Local::now().year();

                    if let Ok(monthly) = self.expense_db.monthly_report(user_id, month as i32, year) {
                        egui::Window::new(format!("📅 Report: {}/{}", month, year)).show(ctx, |ui| {
                            for e in &monthly {
                                ui.label(format!("{:?}", e));
                            }
                        });
                    }
                }

            } else {
                ui.label("⚠ Please login from the top panel ☝ to start tracking expenses.");
            }
        });

        // FOOTER
        egui::TopBottomPanel::bottom("footer_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Rust Expense Tracker — Student B (UI & Export)");
            });
        });
    }
}
