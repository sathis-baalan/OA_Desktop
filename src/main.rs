#[path = "../ui/windows/check_window.rs"]
mod check_window;
#[path = "../ui/windows/dashboard_window.rs"]
mod dashboard_window;
mod database;
#[path = "../ui/windows/login_window.rs"]
mod login_window;
mod state_controller;
#[path = "../ui/windows/user_window.rs"]
mod user_window;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    println!("Open Accounts Desktop");
    println!("Version: V.010 Beta");
    println!("Maxatom Systems");

    check_window::show()
}
