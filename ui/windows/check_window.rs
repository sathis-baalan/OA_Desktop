use crate::dashboard_window::UserSession;
use crate::state_controller::{AppMode, StartupDatabaseState, inspect_database};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

struct OsProfile {
    display_name: &'static str,
    database_path: PathBuf,
}

fn os_check() -> OsProfile {
    let display_name = match std::env::consts::OS {
        "linux" => "Linux OS",
        "windows" => "Windows",
        other => other,
    };
    let database_path = PathBuf::from("crates").join("oa_database").join("data");

    println!("[OS_CHECK] Platform: {display_name}");
    println!("[OS_CHECK] Architecture: {}", std::env::consts::ARCH);
    println!("[OS_CHECK] Database folder: {}", database_path.display());

    OsProfile {
        display_name,
        database_path,
    }
}

fn select_folder(title: &str, current_path: &str) -> Option<String> {
    let mut dialog = rfd::FileDialog::new().set_title(title);
    let path = Path::new(current_path);
    if path.is_dir() {
        dialog = dialog.set_directory(path);
    }
    dialog
        .pick_folder()
        .map(|selected| selected.display().to_string())
}

fn update_database_status(window: &crate::CheckWindow, directory: &Path) {
    window.set_status_message("".into());
    match inspect_database(directory) {
        StartupDatabaseState::Missing => {
            window.set_database_status("NOT FOUND".into());
            window.set_schema_status("NOT INITIALIZED".into());
            window.set_user_status("NOT REGISTERED".into());
            window.set_check_action_label("Create Admin User".into());
        }
        StartupDatabaseState::Ready(status) => {
            window.set_database_status(if status.integrity_ok { "OK" } else { "FAILED" }.into());
            window.set_schema_status(if status.schema_ok { "VALID" } else { "INVALID" }.into());
            window.set_user_status(
                if status.has_primary_user {
                    "FOUND"
                } else {
                    "MISSING"
                }
                .into(),
            );
            window.set_check_action_label("Continue to Login".into());
        }
        StartupDatabaseState::Invalid(message) => {
            window.set_database_status("ERROR".into());
            window.set_schema_status("INVALID".into());
            window.set_user_status("UNKNOWN".into());
            window.set_check_action_label("Database Error".into());
            window
                .set_status_message(format!("Existing database was not changed: {message}").into());
        }
    }
}

fn clear_registration_fields(window: &crate::CheckWindow) {
    window.set_registration_username("".into());
    window.set_registration_username_status("Use 4-20 letters, numbers, or underscores.".into());
    window.set_registration_password("".into());
    window.set_registration_password_status(
        "Use 12+ characters with uppercase, lowercase, a number, and a symbol.".into(),
    );
    window.set_registration_passcode_1("".into());
    window.set_registration_passcode_2("".into());
    window.set_registration_passcode_3("".into());
    window.set_registration_passcode_4("".into());
    window.set_registration_passcode_5("".into());
    window.set_registration_passcode_6("".into());
    window.set_show_registration_password(false);
    window.set_show_registration_passcode(false);
}

fn clear_login_fields(window: &crate::CheckWindow) {
    window.set_login_username("".into());
    window.set_login_password("".into());
    window.set_login_passcode("".into());
    window.set_show_login_password(false);
    window.set_show_login_passcode(false);
}

fn show_dashboard(
    window: &crate::CheckWindow,
    session: UserSession,
    platform: &str,
    active_session: &Rc<RefCell<Option<UserSession>>>,
) {
    window.set_session_username(session.username.clone().into());
    window.set_session_role(session.role.clone().into());
    window.set_session_user_id(session.user_id.to_string().into());
    window.set_session_platform(platform.into());
    window.set_session_mode(if session.demo_mode { "DEMO" } else { "RUN" }.into());
    window.set_current_screen("dashboard".into());
    *active_session.borrow_mut() = Some(session);
}

pub fn show() -> Result<(), slint::PlatformError> {
    let os = os_check();
    let mode = AppMode::from_config(Path::new("config/control_page.json"));
    let window = crate::CheckWindow::new()?;
    let database_directory = os.database_path.clone();
    let database_directory_string = database_directory.to_string_lossy().to_string();
    window.set_platform_title(format!("OPEN ACCOUNTS - {} - Installation", os.display_name).into());
    window.set_database_path(database_directory_string.into());
    window.set_app_mode(mode.label().into());
    update_database_status(&window, &database_directory);

    let active_session: Rc<RefCell<Option<UserSession>>> = Rc::new(RefCell::new(None));

    let database_window = window.as_weak();
    window.on_browse_database(move || {
        if let Some(window) = database_window.upgrade() {
            let current_path = window.get_database_path().to_string();
            if let Some(selected_path) = select_folder("Select Database Folder", &current_path) {
                let selected_path = PathBuf::from(selected_path);
                window.set_database_path(selected_path.to_string_lossy().to_string().into());
                update_database_status(&window, &selected_path);
            }
        }
    });

    let backup_window = window.as_weak();
    window.on_browse_backup(move || {
        if let Some(window) = backup_window.upgrade() {
            let current_path = window.get_backup_path().to_string();
            if let Some(selected_path) = select_folder("Select Backup Folder", &current_path) {
                window.set_backup_path(selected_path.into());
            }
        }
    });

    let start_window = window.as_weak();
    window.on_create_user(move || {
        if let Some(window) = start_window.upgrade() {
            let directory = PathBuf::from(window.get_database_path().to_string());
            match inspect_database(&directory) {
                StartupDatabaseState::Missing => {
                    clear_registration_fields(&window);
                    window.set_status_message("".into());
                    window.set_current_screen("registration".into());
                }
                StartupDatabaseState::Ready(_) => {
                    clear_login_fields(&window);
                    window.set_status_message("".into());
                    window.set_current_screen("login".into());
                }
                StartupDatabaseState::Invalid(message) => {
                    window.set_status_message(
                        format!("Existing database cannot be used or replaced: {message}").into(),
                    );
                }
            }
        }
    });

    let registration_window = window.as_weak();
    window.on_register_user(move || {
        if let Some(window) = registration_window.upgrade() {
            let passcode = [
                window.get_registration_passcode_1(),
                window.get_registration_passcode_2(),
                window.get_registration_passcode_3(),
                window.get_registration_passcode_4(),
                window.get_registration_passcode_5(),
                window.get_registration_passcode_6(),
            ]
            .iter()
            .map(ToString::to_string)
            .collect::<String>();
            let registration = crate::user_window::validate_registration(
                &window.get_registration_username().to_string(),
                &window.get_registration_password().to_string(),
                &passcode,
            );
            let registration = match registration {
                Ok(registration) => registration,
                Err(error) => {
                    window.set_status_message(error.to_string().into());
                    return;
                }
            };
            let (password_hash, passcode_hash) = match crate::user_window::hash_credentials(
                &registration.password,
                &registration.passcode,
            ) {
                Ok(hashes) => hashes,
                Err(error) => {
                    window.set_status_message(error.to_string().into());
                    return;
                }
            };
            let directory = PathBuf::from(window.get_database_path().to_string());
            match crate::database::create_initial_admin(
                &directory,
                &registration.username,
                &password_hash,
                &passcode_hash,
            ) {
                Ok(()) => {
                    update_database_status(&window, &directory);
                    clear_registration_fields(&window);
                    clear_login_fields(&window);
                    window.set_current_screen("login".into());
                }
                Err(error) => {
                    window.set_status_message(format!("User was not created: {error}").into());
                }
            }
        }
    });

    let cancel_window = window.as_weak();
    window.on_cancel_registration(move || {
        if let Some(window) = cancel_window.upgrade() {
            clear_registration_fields(&window);
            update_database_status(&window, Path::new(&window.get_database_path().to_string()));
            window.set_current_screen("check".into());
        }
    });

    let username_validation_window = window.as_weak();
    window.on_username_edited(move || {
        if let Some(window) = username_validation_window.upgrade() {
            let username = window.get_registration_username().to_string();
            let status = if username.trim().is_empty() {
                "Use 4-20 letters, numbers, or underscores."
            } else if crate::user_window::username_is_valid(&username) {
                "Username looks good."
            } else {
                "Username must be 4-20 letters, numbers, or underscores."
            };
            window.set_registration_username_status(status.into());
        }
    });

    let password_validation_window = window.as_weak();
    window.on_password_edited(move || {
        if let Some(window) = password_validation_window.upgrade() {
            let password = window.get_registration_password().to_string();
            let status = if password.is_empty() {
                "Use 12+ characters with uppercase, lowercase, a number, and a symbol."
            } else if crate::user_window::password_is_strong(&password) {
                "Password meets requirements."
            } else {
                "Add the missing length, letter case, number, or symbol requirement."
            };
            window.set_registration_password_status(status.into());
        }
    });

    let login_window = window.as_weak();
    let login_platform = os.display_name.to_owned();
    let login_session = active_session.clone();
    window.on_submit_login(move || {
        if let Some(window) = login_window.upgrade() {
            let directory = PathBuf::from(window.get_database_path().to_string());
            let result = crate::login_window::authenticate(
                &directory,
                &window.get_login_username().to_string(),
                &window.get_login_password().to_string(),
                &window.get_login_passcode().to_string(),
                mode == AppMode::Demo,
            );
            match result {
                Ok(session) => {
                    show_dashboard(&window, session, &login_platform, &login_session);
                }
                Err(error) => window.set_status_message(error.to_string().into()),
            }
        }
    });

    let demo_window = window.as_weak();
    let demo_platform = os.display_name.to_owned();
    let demo_session = active_session.clone();
    window.on_demo_login(move || {
        if mode != AppMode::Demo {
            return;
        }
        if let Some(window) = demo_window.upgrade() {
            let directory = PathBuf::from(window.get_database_path().to_string());
            match crate::login_window::latest_demo_session(&directory) {
                Ok(session) => {
                    show_dashboard(&window, session, &demo_platform, &demo_session);
                }
                Err(error) => window.set_status_message(error.to_string().into()),
            }
        }
    });

    let logout_window = window.as_weak();
    let logout_session = active_session.clone();
    window.on_logout(move || {
        if let Some(window) = logout_window.upgrade() {
            logout_session.borrow_mut().take();
            window.set_session_username("".into());
            window.set_session_role("".into());
            window.set_session_user_id("".into());
            window.set_session_platform("".into());
            window.set_session_mode("".into());
            clear_login_fields(&window);
            window.set_status_message("".into());
            window.set_current_screen("login".into());
        }
    });

    window.on_close_application(|| {
        slint::quit_event_loop().unwrap_or_else(|error| {
            eprintln!("Could not stop the application event loop: {error}");
        });
    });

    window.run()
}
