slint::slint! {
    import { AppWindow } from "uislint/main.slint";
}

fn main() {
    let ui = AppWindow::new().unwrap();
    ui.run().unwrap();
}