use std::sync::{Arc, Mutex};
use std::str::FromStr;
use slint::ComponentHandle;
use slint::VecModel;
use std::rc::Rc;


use crate::services::app_service::AppService;
use crate::db::models::Category;

use crate::app::state::AppState;
use slint::Model;

use crate::{
    AppWindow,
    Page,
    HomeTransaction,
};


use slint::{ModelRc, SharedString};

pub fn wire_ui(
    ui: &AppWindow,
    app_service: Arc<AppService>,
    app_state: Arc<Mutex<AppState>>,
) {
   ui.on_login_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let app_state = app_state.clone();

    move |username: slint::SharedString, password: slint::SharedString| {
        if let Some(ui) = ui.upgrade() {
            match app_service.login(&username, &password) {
                Ok(user_id) => {
                    ui.set_login_error("".into());

                    app_state.lock().unwrap().current_user_id = Some(user_id);

                     if let Ok(Some(user)) =
                        app_service.user_service.get_user(user_id)
                    {
                        ui.set_user_name(user.username.into());
                    }

                    ui.set_current_page(Page::Home);
                    load_home_data(&ui, &app_service, user_id);
                }
                Err(e) => {
                    ui.set_login_error(format!("Login failed: {}", e).into());
                }
            }
        }
    }
});




    ui.on_signup_clicked({
        let ui = ui.as_weak();
        move || {
            if let Some(ui) = ui.upgrade() {
                ui.set_current_page(Page::Signup);
            }
        }
    });

    ui.on_signup_page_login_clicked({
        let ui = ui.as_weak();
        move || {
            if let Some(ui) = ui.upgrade() {
                ui.set_current_page(Page::Login);
            }
        }
    });

    ui.on_signup_page_signup_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();

    move || {
        if let Some(ui) = ui.upgrade() {
            let username = ui.get_signup_username().trim().to_string();
            let email = ui.get_signup_email().trim().to_string();
            let password = ui.get_signup_password().trim().to_string();
            let confirm = ui.get_signup_confirm_password().trim().to_string();

            ui.set_signup_error("".into());

            if username.is_empty() || email.is_empty() || password.is_empty() || confirm.is_empty() {
                ui.set_signup_error("All fields are required".into());
                return;
            }

            if password != confirm {
                ui.set_signup_error("Passwords do not match".into());
                return;
            }

            match app_service.register(&username, &email, &password) {
                Ok(_) => {
                    ui.set_signup_username("".into());
                    ui.set_signup_email("".into());
                    ui.set_signup_password("".into());

                    ui.set_current_page(Page::Login);
                }
                Err(e) => {
                    ui.set_signup_error(e.to_string().into());
                }
            }
        }
    }
});

ui.on_add_balance_save_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let app_state = app_state.clone();

    move || {
        if let Some(ui) = ui.upgrade() {
            let user_id = app_state.lock().unwrap().current_user_id;

            let user_id = match user_id {
                Some(id) => id,
                None => return,
            };

            let amount_str = ui.get_amount();
            let amount: f64 = amount_str.parse().unwrap_or(0.0);

            if amount <= 0.0 {
                ui.set_add_balance_error("Amount must be greater than 0".into());
                return;
            }

            if let Err(e) = app_service.add_money(user_id, amount) {
                ui.set_add_balance_error(e.to_string().into());
                return;
            }

            ui.set_amount("".into());
            ui.set_add_balance_error("".into());

            load_home_data(&ui, &app_service, user_id);

            ui.set_current_page(Page::Home);
        }
    }
});

ui.on_add_expense_clicked({
    let ui = ui.as_weak();

    move || {
        if let Some(ui) = ui.upgrade() {

            let categories =
                crate::services::expense_service::ExpenseService::available_categories();

            let model = slint::ModelRc::from(std::rc::Rc::new(
                slint::VecModel::from(
                    categories
                        .into_iter()
                        .map(slint::SharedString::from)
                        .collect::<Vec<_>>(),
                ),
            ));

            ui.set_available_categories(model);
            ui.set_selected_category_index(0);

            ui.set_name("".into());
            ui.set_amount("".into());
            ui.set_description("".into());

            ui.set_current_page(Page::AddExpense);
        }
    }
});



   ui.on_add_expense_save_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let app_state = app_state.clone();

    move || {
        if let Some(ui) = ui.upgrade() {
            let user_id = match app_state.lock().unwrap().current_user_id {
                Some(id) => id,
                None => return,
            };

            let amount: f64 = ui.get_amount().parse().unwrap_or(0.0);
            if amount <= 0.0 {
                ui.set_add_expense_error("Amount must be greater than 0".into());
                return;
            }

            let index = ui.get_selected_category_index() as usize;
            let categories = ui.get_available_categories();

            let category_str = match categories.row_data(index) {
                Some(c) => c,
                None => {
                    ui.set_add_expense_error("Please select a category".into());
                    return;
                }
            };

            let category = match Category::from_str(category_str.as_str()) {
                Ok(c) => c,
                Err(_) => {
                    ui.set_add_expense_error("Invalid category".into());
                    return;
                }
            };

            let name = ui.get_name().to_string();
            if name.trim().is_empty() {
                ui.set_add_expense_error("Name is required".into());
                return;
            }

            let description = ui.get_description().to_string();

            match app_service.add_expense(
                user_id,
                amount,
                category,
                name,
                description,
            ) {
                Ok(_) => {
                    ui.set_name("".into());
                    ui.set_amount("".into());
                    ui.set_description("".into());
                    ui.set_add_expense_error("".into());

                    load_home_data(&ui, &app_service, user_id);
                    ui.set_current_page(Page::Home);
                }
                Err(e) => {
                    ui.set_add_expense_error(e.to_string().into());
                }
            }
        }
    }
});

ui.on_set_budget_save_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let app_state = app_state.clone();

    move || {
        if let Some(ui) = ui.upgrade() {
            let user_id = match app_state.lock().unwrap().current_user_id {
                Some(id) => id,
                None => return,
            };

            let budget_str = ui.get_amount();
            let budget: f64 = budget_str.parse().unwrap_or(-1.0);

            if budget < 0.0 {
                ui.set_set_budget_error("Budget must be zero or greater".into());
                return;
            }

            if let Err(e) = app_service.set_budget(user_id, budget) {
                ui.set_set_budget_error(e.to_string().into());
                return;
            }

            ui.set_amount("".into());
            ui.set_set_budget_error("".into());

            load_home_data(&ui, &app_service, user_id);
            ui.set_current_page(Page::Home);
        }
    }
});

ui.on_transaction_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();

    move |expense_id| {
        if let Some(ui) = ui.upgrade() {
            if let Ok(expense) = app_service.get_expense_by_id(expense_id) {
                ui.set_details_category(expense.category.to_string().into());
                ui.set_details_amount(format!("-${:.2}", expense.amount).into());
                let date = chrono::DateTime::<chrono::Utc>::from_timestamp(expense.timestamp, 0)
                    .unwrap()
                    .with_timezone(&chrono::Local)
                    .format("%a, %d %b %Y %H:%M")
                    .to_string();

                ui.set_details_date(date.into());

                ui.set_details_store(expense.store_name.into());
                ui.set_details_description(expense.description.into());

                ui.set_current_page(Page::TransactionDetails);
            }
        }
    }
});



}

fn load_home_data(
    ui: &AppWindow,
    app_service: &AppService,
    user_id: i32,
) {
    if let Ok(summary) = app_service.get_finance_summary(user_id) {
        ui.set_total_balance(summary.balance as f32);
        ui.set_budget(summary.budget as f32);  
        ui.set_left_budget(summary.budget_left as f32);
        ui.set_expenses(summary.total_expenses as f32);
    }

    if let Ok(data) = app_service.get_recent_transactions(user_id, 10) {
        let transactions = map_home_transactions(data);

        ui.set_home_transactions(
            ModelRc::from(Rc::new(VecModel::from(transactions)))
        );
    }
}


fn map_home_transactions(
    data: Vec<(i32, i64, f64, String)>
) -> Vec<HomeTransaction> {
    data.into_iter()
        .map(|(id, timestamp, amount, category)| {
            let date = chrono::DateTime::<chrono::Utc>::from_timestamp(timestamp, 0)
                .unwrap()
                .with_timezone(&chrono::Local)
                .format("%d %b")
                .to_string();

            HomeTransaction {
                id,
                title: category.into(),
                date: date.into(),
                amount: format!("-${:.2}", amount).into(),
                positive: false,
            }
        })
        .collect()
}

