mod db;

use chrono::{DateTime, Local, NaiveDateTime, Utc};
use text_io::read;

use db::operations::user_operations::UserDB;
use db::operations::expense_operations::ExpenseDB;
use db::models::{User, Expense};

fn main() {
    let user_db = UserDB::new("expenses.db").expect("Failed to open user DB");
    let expense_db = ExpenseDB::new("expenses.db").expect("Failed to open expense DB");

    println!("=== EXPENSE TRACKER TEST ===");

    loop {
        println!("\n1) Register");
        println!("2) Login");
        println!("3) Exit");

        print!("Choose: ");
        let choice: i32 = read!();

        match choice {
            1 => register_user(&user_db),
            2 => {
                if let Some(user_id) = login_user(&user_db) {
                    println!("Logged in as user {}", user_id);
                    main_menu(&expense_db, user_id);
                } else {
                    println!("❌ Invalid username or password.");
                }
            }
            3 => {
                println!("Goodbye.");
                return;
            }
            _ => println!("Invalid choice."),
        }
    }
}

fn register_user(user_db: &UserDB) {
    println!("--- Register ---");

    print!("Username: ");
    let username: String = read!();

    print!("Email: ");
    let email: String = read!();

    print!("Password: ");
    let password: String = read!();

    user_db.register_user(&username, &email, &password)
        .expect("Failed to register user");

    println!("✔ User registered!");
}

fn login_user(user_db: &UserDB) -> Option<i32> {
    println!("--- Login ---");

    print!("Username: ");
    let username: String = read!();

    print!("Password: ");
    let password: String = read!();

    user_db.login(&username, &password).unwrap()
}

fn main_menu(expense_db: &ExpenseDB, user_id: i32) {
    loop {
        println!("\n--- MENU ---");
        println!("1) Add Expense");
        println!("2) List Expenses");
        println!("3) Logout");

        print!("Choose: ");
        let choice: i32 = read!();

        match choice {
            1 => add_expense(expense_db, user_id),
            2 => list_expenses(expense_db, user_id),
            3 => break,
            _ => println!("Invalid option."),
        }
    }
}

fn add_expense(db: &ExpenseDB, user_id: i32) {
    println!("--- Add Expense ---");

    print!("Amount: ");
    let amount: f64 = read!();

    print!("Category: ");
    let category: String = read!();

    print!("Store Name: ");
    let store_name: String = read!();

    print!("Description: ");
    let description: String = read!();

    let expense = Expense {
        id: None,
        user_id,
        amount,
        category,
        store_name,
        description,
        timestamp: Utc::now().timestamp(),
    };

    db.add_expense(&expense).unwrap();
    println!("✔ Expense added!");
}

fn list_expenses(db: &ExpenseDB, user_id: i32) {
    println!("--- Your Expenses ---");

    let list = db.list_expenses(user_id).unwrap();

    for ex in list {
        let naive = NaiveDateTime::from_timestamp_opt(ex.timestamp, 0).unwrap();

        let utc_dt: DateTime<Utc> = DateTime::<Utc>::from_utc(naive, Utc);

        let local_dt: DateTime<Local> = DateTime::<Local>::from(utc_dt);

        let formatted = local_dt.format("%a, %d %b %Y %H:%M:%S %Z");

        println!(
            "[ID {:?}] {} EGP | {} @ {} ({}) | {}",
            ex.id,
            ex.amount,
            ex.category,
            ex.store_name,
            ex.description,
            formatted
        );
    }

}

