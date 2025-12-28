use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone,PartialEq, Eq)]
pub enum Category {
    Food,
    Transport,
    Entertainment,
    Shopping,
    Bills,
    Health,
    Other,
    Income,
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Category::Food => "Food",
            Category::Transport => "Transport",
            Category::Entertainment => "Entertainment",
            Category::Shopping => "Shopping",
            Category::Bills => "Bills",
            Category::Health => "Health",
            Category::Other => "Other",
            Category::Income => "Income",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for Category {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Food" => Ok(Category::Food),
            "Transport" => Ok(Category::Transport),
            "Entertainment" => Ok(Category::Entertainment),
            "Shopping" => Ok(Category::Shopping),
            "Bills" => Ok(Category::Bills),
            "Health" => Ok(Category::Health),
            "Other" => Ok(Category::Other),
            "Income" => Ok(Category::Income),
            _ => Err(()),
        }
    }
}

pub struct Expense {
    pub id: Option<i32>,
    pub user_id: i32,
    pub amount: f64,
    pub category: Category,
    pub store_name: Option<String>,
    pub description: Option<String>,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct User {
    pub id: Option<i32>,
    pub username: String,
    pub email: String,
    pub password_hash: String,
}

#[allow(dead_code)]
pub struct Finance {
    pub user_id: i32,
    pub balance: f64,
    pub budget: f64,
}
