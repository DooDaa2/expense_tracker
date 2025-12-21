slint::slint! {
    import { AppWindow } from "uislint/main.slint";
}

use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use std::str::FromStr;

mod db;
mod services;
mod export;

use db::models::Category;
use db::init::init_db;
use services::app_service::AppService;

// ==========================================================
// Shared App State
// ==========================================================
#[derive(Default)]
struct AppState {
    current_user_id: Option<i32>,
}

fn main() {
    // ==========================================================
    // Database
    // ==========================================================
    let conn = Arc::new(
        Connection::open("app.db").expect("DB open failed"),
    );

    init_db(&conn).expect("DB init failed");

    // ==========================================================
    // Services & State
    // ==========================================================
    let app_service = Arc::new(AppService::new(conn));
    let app_state = Arc::new(Mutex::new(AppState::default()));

    // ==========================================================
    // UI
    // ==========================================================
    let ui = AppWindow::new().unwrap();

    // ==========================================================
    // LOGIN (Login Page → Home)
    // ==========================================================
    ui.on_login_clicked({
        let ui_weak = ui.as_weak();
        let app_service = app_service.clone();
        let app_state = app_state.clone();

        move |u, p| {
            if let Some(ui) = ui_weak.upgrade() {
                match app_service.login(&u, &p) {
                    Ok(id) => {
                        {
                            let mut state = app_state.lock().unwrap();
                            state.current_user_id = Some(id);
                        }

                        ui.set_current_page(Page::Home);
                        load_home_data(&ui, &app_service, id);
                    }
                    Err(e) => {
                        eprintln!("Login failed: {}", e);
                    }
                }
            }
        }
    });

    // ==========================================================
    // LOGIN PAGE → SIGNUP PAGE
    // ==========================================================
    ui.on_signup_clicked({
        let ui_weak = ui.as_weak();

        move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_current_page(Page::Signup);
            }
        }
    });

    // ==========================================================
    // SIGNUP PAGE → LOGIN PAGE
    // ==========================================================
    ui.on_signup_page_login_clicked({
        let ui_weak = ui.as_weak();

        move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_current_page(Page::Login);
            }
        }
    });

    // ==========================================================
    // SIGNUP SUBMIT (TEMP LOGIC)
    // ==========================================================
// ==========================================================
// SIGNUP SUBMIT (REAL DB LOGIC)
// ==========================================================
ui.on_signup_page_signup_clicked({
    let ui_weak = ui.as_weak();
    let app_service = app_service.clone();

    move || {
        if let Some(ui) = ui_weak.upgrade() {
            let username = ui.get_signup_username().trim().to_string();
            let email = ui.get_signup_email().trim().to_string();
            let password = ui.get_signup_password().trim().to_string();

            match app_service.register(&username, &email, &password) {
                Ok(_) => {
                    println!("Signup successful");
                    ui.set_current_page(Page::Login);
                }
                Err(e) => {
                    eprintln!("Signup failed: {}", e);
                }
            }
        }
    }
});



    // ==========================================================
    // ADD EXPENSE
    // ==========================================================
    ui.on_add_expense_save_clicked({
        let ui_weak = ui.as_weak();
        let app_service = app_service.clone();
        let app_state = app_state.clone();

        move || {
            if let Some(ui) = ui_weak.upgrade() {
                let user_id = {
                    let state = app_state.lock().unwrap();
                    state.current_user_id
                };

                if let Some(user_id) = user_id {
                    let amount: f64 = ui.get_amount().parse().unwrap_or(0.0);
                    let category =
                        Category::from_str(&ui.get_category()).unwrap();
                    let name = ui.get_name().to_string();
                    let desc = ui.get_description().to_string();

                    if let Err(e) = app_service.add_expense(
                        user_id,
                        amount,
                        category,
                        name,
                        desc,
                    ) {
                        eprintln!("Add expense failed: {}", e);
                        return;
                    }

                    load_home_data(&ui, &app_service, user_id);
                    ui.set_current_page(Page::Home);
                }
            }
        }
    });

    // ==========================================================
    // Run UI
    // ==========================================================
    ui.run().unwrap();
}

// ==========================================================
// Helpers
// ==========================================================
fn load_home_data(ui: &AppWindow, app: &Arc<AppService>, user_id: i32) {
    if let Ok(summary) = app.get_finance_summary(user_id) {
        ui.set_total_balance(summary.balance as f32);
        ui.set_left_budget(summary.budget_left as f32);
        ui.set_expenses(summary.total_expenses as f32);
    }
}
