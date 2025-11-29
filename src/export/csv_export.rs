use std::fs::File;
use std::io::Write;
use crate::models::Expense;

pub fn export_all_csv(expenses: Vec<Expense>, username: &str) {
    let filename = format!("{}_expenses.csv", username);
    let mut file = File::create(&filename).expect("Failed to create CSV file");

    writeln!(file, "id,amount,category,store_name,description,timestamp").unwrap();

    for e in &expenses {
        writeln!(
            file,
            "{},{},{},{},{},{}",
            e.id.unwrap_or(0),
            e.amount,
            e.category,
            e.store_name,
            e.description,
            e.timestamp
        ).unwrap();
    }

    println!("✅ CSV exported to {}", filename);
}

pub fn export_all_txt(expenses: Vec<Expense>, username: &str) {
    let filename = format!("{}_expenses.txt", username);
    let mut file = File::create(&filename).expect("Failed to create TXT file");

    writeln!(file, "💰 Expense Report for {}\n", username).unwrap();

    for e in &expenses {
        writeln!(
            file,
            "ID: {}\nAmount: ${}\nCategory: {}\nStore: {}\nDescription: {}\nTime: {}\n----------------------\n",
            e.id.unwrap_or(0), e.amount, e.category, e.store_name, e.description, e.timestamp
        ).unwrap();
    }

    println!("✅ TXT exported to {}", filename);
}
