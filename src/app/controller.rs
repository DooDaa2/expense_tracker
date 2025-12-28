use std::sync::{Arc, Mutex};
use std::str::FromStr;
use slint::ComponentHandle;
use slint::VecModel;
use std::rc::Rc;
use chrono::{Datelike, Local};

use std::fs;
use std::path::Path;
const SESSION_FILE: &str = "session.txt";




use std::collections::HashMap;




use crate::export::csv_export;

use crate::services::app_service::AppService;
use crate::db::models::Category;

use crate::app::state::AppState;
use slint::Model;

use crate::{
    AppWindow,
    Page,
    HomeTransaction,
    StatItemModel,
    
};

fn save_session(user_id: i32) {
    let _ = fs::write(SESSION_FILE, user_id.to_string());
}

fn load_session() -> Option<i32> {
    if !Path::new(SESSION_FILE).exists() {
        return None;
    }

    fs::read_to_string(SESSION_FILE)
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
}

fn clear_session() {
    let _ = fs::remove_file(SESSION_FILE);
}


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

    move |username: SharedString, password: SharedString| {
        if let Some(ui) = ui.upgrade() {
            match app_service.login(&username, &password) {
                Ok(user_id) => {

                    app_state.lock().unwrap().current_user_id = Some(user_id);
                        if ui.get_remember_me() {
                                save_session(user_id);
                            }

                if let Ok(Some(user)) = app_service.user_service.get_user(user_id) {
                    ui.set_user_name(user.username.clone().into()); 
                    ui.set_profile_name(user.username.clone().into());
                    ui.set_profile_username(format!("@{}", user.username).into());
                    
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
                ui.set_signup_username("".into());
                ui.set_signup_email("".into());
                ui.set_signup_password("".into());
                ui.set_signup_confirm_password("".into());
                ui.set_signup_error("".into());

                ui.set_login_error("".into());
                ui.set_login_username("".into());
                ui.set_login_password("".into());
                ui.set_remember_me(false);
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

ui.on_add_balance({
    let ui = ui.as_weak();
    move || {
        if let Some(ui) = ui.upgrade() {
            ui.set_amount("".into());
            ui.set_add_balance_error("".into());
            ui.set_parsed_amount(-1.0);

            ui.set_current_page(Page::AddBalance);
        }
    }
});

ui.on_send_balance({
    let ui = ui.as_weak();
    move || {
        if let Some(ui) = ui.upgrade() {
            ui.set_new_budget("".into());
            ui.set_set_budget_error("".into());
            ui.set_parsed_budget(-1.0);

            ui.set_current_page(Page::SetBudget);
        }
    }
});

ui.on_set_budget_back({
    let ui = ui.as_weak();
    move || {
        if let Some(ui) = ui.upgrade() {
            ui.set_current_page(Page::Home);
        }
    }
});

ui.on_add_balance_back({
    let ui = ui.as_weak();
    move || {
        if let Some(ui) = ui.upgrade() {
            ui.set_current_page(Page::Home);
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
            let parsed: f64 = amount_str.parse().unwrap_or(0.0);
            ui.set_parsed_amount(parsed as f32);

            if parsed <= 0.0 {
                ui.set_add_balance_error("Amount must be greater than 0".into());
                return;
            }

            if let Err(e) = app_service.add_money(user_id, parsed) {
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
            ui.set_expense_amount("".into());
            ui.set_add_expense_error("".into());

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

            let amount: f64 = ui.get_expense_amount().parse().unwrap_or(0.0);
            if amount <= 0.0 {
                ui.set_add_expense_error("Amount must be greater than 0".into());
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
                    ui.set_expense_amount("".into());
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

ui.on_budget_changed({
    let ui = ui.as_weak();
    move |text: slint::SharedString| {
        if let Some(ui) = ui.upgrade() {
            let parsed = text.parse::<f64>().unwrap_or(0.0);
            ui.set_parsed_budget(parsed as f32);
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

            let budget_str = ui.get_new_budget();
            let budget: f64 = budget_str.parse().unwrap_or(-1.0);

            if budget < 0.0 {
                ui.set_set_budget_error("Budget must be zero or greater".into());
                return;
            }

            if let Err(e) = app_service.set_budget(user_id, budget) {
                ui.set_set_budget_error(e.to_string().into());
                return;
            }

            ui.set_new_budget("".into());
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
                let amount_text = match expense.category {
                        Category::Income => format!("+${:.2}", expense.amount),
                        _ => format!("-${:.2}", expense.amount),
                    };

                    ui.set_details_amount(amount_text.into());
                    let date = chrono::DateTime::<chrono::Utc>::from_timestamp(expense.timestamp, 0)
                    .unwrap()
                    .with_timezone(&chrono::Local)
                    .format("%a, %d %b %Y %H:%M")
                    .to_string();

                ui.set_details_date(date.into());
                ui.set_details_store(
                    expense.store_name.unwrap_or("—".to_string()).into()
                );

                ui.set_details_description(
                    expense.description.unwrap_or("No description".to_string()).into()
                );


                ui.set_current_page(Page::TransactionDetails);
            }
        }
    }
});

ui.on_amount_changed({
    let ui = ui.as_weak();
    move |text: slint::SharedString| {
        if let Some(ui) = ui.upgrade() {
            let parsed = text.parse::<f32>().unwrap_or(0.0);
            ui.set_parsed_amount(parsed);
        }
    }
});

ui.on_expense_amount_changed({
    let ui = ui.as_weak();
    move |text: slint::SharedString| {
        if let Some(ui) = ui.upgrade() {
            let parsed = text.parse::<f64>().unwrap_or(0.0);
            ui.set_expense_parsed_amount(parsed as f32);
        }
    }
});
ui.on_extract_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let app_state = app_state.clone();

    move || {
        let ui = match ui.upgrade() {
            Some(u) => u,
            None => return,
        };

        let user_id = match app_state.lock().unwrap().current_user_id {
            Some(id) => id,
            None => return,
        };

        ui.set_extract_error_message("".into());
        ui.set_extract_success_message("".into());

        let username = ui.get_user_name().to_string();

        if ui.get_extract_is_monthly() {
            let month: i32 = match ui.get_extract_month().parse() {
                Ok(m) if (1..=12).contains(&m) => m,
                _ => {
                    ui.set_extract_error_message("Invalid month (1–12)".into());
                    return;
                }
            };

            let year: i32 = match ui.get_extract_year().parse() {
                Ok(y) => y,
                _ => {
                    ui.set_extract_error_message("Invalid year".into());
                    return;
                }
            };
            

match app_service.get_monthly_report_raw(user_id, month, year) {
    Ok(expenses) => {
        if expenses.is_empty() {
            ui.set_extract_error_message(
                "No expenses found for this month".into()
            );
            return;
        }

        csv_export::export_all_csv(expenses, &username);
        ui.set_extract_success_message("CSV exported successfully".into());
    }
    Err(e) => {
        ui.set_extract_error_message(e.to_string().into());
    }
}


        } else {
            let year: i32 = match ui.get_extract_year().parse() {
                Ok(y) => y,
                _ => {
                    ui.set_extract_error_message("Invalid year".into());
                    return;
                }
            };

match app_service.get_yearly_report_raw(user_id, year) {
    Ok(expenses) => {
        if expenses.is_empty() {
            ui.set_extract_error_message(
                "No expenses found for this year".into()
            );
            return;
        }

        csv_export::export_all_csv(expenses, &username);
        ui.set_extract_success_message("CSV exported successfully".into());
    }
    Err(e) => {
        ui.set_extract_error_message(e.to_string().into());
    }
}

        }
    }
});


ui.on_see_all_clicked({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let state = app_state.clone();

    move || {
        let ui = ui.unwrap();
        let user_id = state.lock().unwrap().current_user_id.unwrap();

        if let Ok(expenses) = app_service.list_expenses(user_id) {
            let txs = expenses.into_iter().map(|e| {
                let positive = e.category == "Income";

                let amount = if positive {
                    format!("+${:.2}", e.amount)
                } else {
                    format!("-${:.2}", e.amount)
                };

                let date = chrono::DateTime::<chrono::Utc>::from_timestamp(e.timestamp, 0)
                    .unwrap()
                    .with_timezone(&chrono::Local)
                    .format("%d %b")
                    .to_string();

                HomeTransaction {
                    id: e.id.unwrap(),
                    title: e.category.to_string().into(),
                    date: date.into(),
                    amount: amount.into(),
                    positive,
                }
            }).collect::<Vec<_>>();

            ui.set_all_transactions(
                ModelRc::from(Rc::new(VecModel::from(txs)))
            );

            ui.set_current_page(Page::Transactions);
        }
    }
});

ui.on_load_statistics({
    let ui = ui.as_weak();
    let app_service = app_service.clone();
    let app_state = app_state.clone();


    move || {
        let ui = match ui.upgrade() {
            Some(u) => u,
            None => return,
        };

        let user_id = match app_state.lock().unwrap().current_user_id {
            Some(id) => id,
            None => return,
        };

        ui.set_stats_category_stats(ModelRc::default());
        ui.set_stats_top_spending(ModelRc::default());

        let is_monthly = ui.get_stats_is_monthly();

        let now = Local::now();
        let current_year = now.year();
        let current_month = now.month() as i32;

        let expenses = if is_monthly {
            app_service
                .get_monthly_report_raw(user_id, current_month, current_year)
                .unwrap_or_default()
        } else {
            app_service
                .get_yearly_report_raw(user_id, current_year)
                .unwrap_or_default()
        };


        let expenses: Vec<_> = expenses
            .into_iter()
            .filter(|e| e.category != Category::Income)
            .collect();

        if expenses.is_empty() {
            return;
        }

        let mut totals: HashMap<String, f64> = HashMap::new();
        let mut grand_total = 0.0;

        for e in &expenses {
            *totals.entry(e.category.to_string()).or_insert(0.0) += e.amount;
            grand_total += e.amount;
        }

        let mut category_models: Vec<StatItemModel> = totals
            .into_iter()
            .map(|(cat, total)| StatItemModel {
                title: cat.into(),
                amount: format!("${:.2}", total).into(),
                percent: (total / grand_total) as f32,
            })
            .collect();

        category_models.sort_by(|a, b| {
            b.percent
                .partial_cmp(&a.percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        });


        ui.set_stats_category_stats(
            ModelRc::from(Rc::new(VecModel::from(category_models)))
        );

        if let Ok(top) = app_service.get_top_spending(user_id) {
            let top_models: Vec<StatItemModel> = top
                .into_iter()
                .map(|(cat, total)| StatItemModel {
                    title: cat.into(),
                    amount: format!("- ${:.2}", total).into(),
                    percent: 0.0,
                })
                .collect();

            ui.set_stats_top_spending(
                ModelRc::from(Rc::new(VecModel::from(top_models)))
            );
        }
    }
});

ui.on_logout_clicked({
    let ui = ui.as_weak();
    let app_state = app_state.clone();

    move || {
        if let Some(ui) = ui.upgrade() {
            app_state.lock().unwrap().current_user_id = None;
            clear_session();
            ui.set_user_name("".into());
            ui.set_profile_name("".into());
            ui.set_profile_username("".into());

            ui.set_home_transactions(ModelRc::default());
            ui.set_stats_category_stats(ModelRc::default());
            ui.set_stats_top_spending(ModelRc::default());

            ui.set_current_page(Page::Login);
        }
    }
});

           
            if let Some(user_id) = load_session() {
                app_state.lock().unwrap().current_user_id = Some(user_id);

                if let Ok(Some(user)) = app_service.user_service.get_user(user_id) {
                    ui.set_user_name(user.username.clone().into());
                    ui.set_profile_name(user.username.clone().into());
                    ui.set_profile_username(format!("@{}", user.username).into());
                }

                ui.set_current_page(Page::Home);
                load_home_data(ui, &app_service, user_id);
            }



}

fn format_currency(value: f64) -> String {
    let s = format!("{:.2}", value.abs());
    let mut chars = s.chars().collect::<Vec<_>>();

    let dot = chars.len() - 3;
    let mut i = dot as isize - 3;

    while i > 0 {
        chars.insert(i as usize, ',');
        i -= 3;
    }

    if value < 0.0 {
        format!("-{}", chars.into_iter().collect::<String>())
    } else {
        chars.into_iter().collect()
    }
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
        ui.set_budget_percentage_used(summary.budget_percentage_used as f32);

        ui.set_total_balance_text(format!("$ {}", format_currency(summary.balance)).into());
        ui.set_left_budget_text(format!("$ {}", format_currency(summary.budget_left)).into());
        ui.set_expenses_text(format!("$ {}", format_currency(summary.total_expenses)).into());
        ui.set_budget_text( format!("$ {}", format_currency(summary.budget)).into());


    }

    if let Ok(data) = app_service.get_recent_transactions(user_id, 12) {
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

            let is_income = category == "Income";

            HomeTransaction {
                id,
                title: category.clone().into(),
                date: date.into(),
                amount: format!(
                    "{}${}",
                    if is_income { "+" } else { "-" },
                    format_currency(amount)
                ).into(),

                positive: is_income, 
            }
        })
        .collect()
}

