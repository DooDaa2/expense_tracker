#![allow(deprecated)]
slint::slint! {
    import { AppWindow } from "uislint/main.slint";
}


use std::sync::{Arc, Mutex};
use rusqlite::Connection;

mod db;
mod services;
mod export;
mod app;

use db::init::init_db;
use services::app_service::AppService;
use app::controller::wire_ui;
use app::state::AppState;

fn main() {
    let conn = Arc::new(Connection::open("expenses.db").expect("DB open failed"));
    init_db(&conn).expect("DB init failed");

    let app_service = Arc::new(AppService::new(conn));
    let app_state = Arc::new(Mutex::new(AppState::default()));

    let ui = AppWindow::new().unwrap();

    wire_ui(&ui, app_service, app_state);

    ui.run().unwrap();
}
