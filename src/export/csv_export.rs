use std::fs::File;
use std::io::Write;
use chrono::Local;
use crate ::db::models::Expense;

pub fn export_all_csv(expenses: Vec<Expense>, username: &str) {
    let fname = format!("{}_expenses.csv", username);
    let mut f = File::create(&fname).expect("Failed to create CSV");
    writeln!(f, "id,user_id,amount,category,store_name,description,timestamp").unwrap();
    for e in &expenses {
        writeln!(
            f, "{},{},{},{},{},{},{}",
            e.id.unwrap_or(0),
            e.user_id,
            e.amount,
            e.category,
            e.store_name.as_deref().unwrap_or("N/A"),
            e.description.as_deref().unwrap_or("N/A"),
            e.timestamp
        ).unwrap();
    }
}

pub fn export_all_txt(expenses: Vec<Expense>, username: &str) {
    let fname = format!("{}_expenses.txt", username);
    let mut f = File::create(&fname).expect("Failed to create TXT");
    for e in &expenses {
        writeln!(
            f,
            "ID: {}\nAmount: ${:.2}\nCategory: {}\nStore: {}\nDescription: {}\nTime: {}\n-----------\n",
            e.id.unwrap_or(0),
            e.amount,
            e.category,
            e.store_name.as_deref().unwrap_or("N/A"),
            e.description.as_deref().unwrap_or("N/A"),
            e.timestamp
        ).unwrap();
    }
}
