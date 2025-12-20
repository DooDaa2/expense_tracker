use rusqlite::Connection;
use std::sync::Arc;
use text_io::read;

mod db;
mod services;
use crate::db::models::Category;
use std::str::FromStr;

use db::init::init_db;
use services::app_service::AppService;

fn main() {
    println!("=== SERVICE LAYER TEST ===");

    let conn = Connection::open("expenses.db").expect("Failed to open DB");
    init_db(&conn).expect("Failed to init DB");
    let conn = Arc::new(conn);

    let app = AppService::new(Arc::clone(&conn));

    loop {
        println!("\n1) Register");
        println!("2) Login");
        println!("3) Exit");
        print!("Choose: ");

        let choice: i32 = read!();

        match choice {
            1 => register(&app),
            2 => {
                if let Some(user_id) = login(&app) {
                    main_menu(&app, user_id);
                }
            }
            3 => break,
            _ => println!("Invalid choice"),
        }
    }
}


fn register(app: &AppService) {
    print!("Username: ");
    let username: String = read!();

    print!("Email: ");
    let email: String = read!();

    print!("Password: ");
    let password: String = read!();

    match app.register(&username, &email, &password) {
        Ok(_) => println!(" User registered"),
        Err(e) => println!(" {}", e),
    }
}

fn login(app: &AppService) -> Option<i32> {
    print!("Username: ");
    let username: String = read!();

    print!("Password: ");
    let password: String = read!();

    match app.login(&username, &password) {
        Ok(user_id) => {
            println!(" Logged in (user_id = {})", user_id);
            Some(user_id)
        }
        Err(e) => {
            println!(" {}", e);
            None
        }
    }
}


fn main_menu(app: &AppService, user_id: i32) {
    loop {
        println!("\n--- MAIN MENU ---");
        println!("1) Add Expense");
        println!("2) List Expenses");
        println!("3) Add Money");
        println!("4) Finance Summary");
        println!("5) Logout");
        print!("Choose: ");

        let choice: i32 = read!();

        match choice {
            1 => add_expense(app, user_id),
            2 => list_expenses(app, user_id),
            3 => add_money(app, user_id),
            4 => finance_summary(app, user_id),
            5 => break,
            _ => println!("Invalid option"),
        }
    }
}


fn add_expense(app: &AppService, user_id: i32) {
    print!("Amount: ");
    let amount: f64 = read!();

    print!("Category (Food, Transport, Entertainment, Shopping, Bills, Health, Other): ");
    let category_input: String = read!();

    let category = match Category::from_str(&category_input) {
        Ok(c) => c,
        Err(_) => {
            println!("Invalid category");
            return;
        }
    };

    print!("Store: ");
    let store: String = read!();

    print!("Description: ");
    let desc: String = read!();

    match app.add_expense(
        user_id,
        amount,
        category,  
        store,
        desc,
    ) {
        Ok(_) => println!("Expense added"),
        Err(e) => println!("{}", e),
    }
}

fn list_expenses(app: &AppService, user_id: i32) {
    match app.list_expenses(user_id) {
        Ok(list) => {
            for e in list {
                println!(
                    "[{}] {} | {} | {} | {}",
                    e.id.unwrap(),
                    e.formatted_date,
                    e.category,
                    e.amount,
                    e.description
                );
            }
        }
        Err(e) => println!(" {}", e),
    }
}


fn add_money(app: &AppService, user_id: i32) {
    print!("Amount to add: ");
    let amount: f64 = read!();

    match app.add_money(user_id, amount) {
        Ok(_) => println!(" Money added"),
        Err(e) => println!(" {}", e),
    }
}

fn finance_summary(app: &AppService, user_id: i32) {
    match app.get_finance_summary(user_id) {
        Ok(s) => {
            println!(" Balance: {}", s.balance);
            println!(" Budget: {}", s.budget);
            println!(" Total expenses: {}", s.total_expenses);
            println!(" Budget left: {}", s.budget_left);
            println!(" Used: {:.2}%", s.budget_percentage_used);
        }
        Err(e) => println!(" {}", e),
    }
}
