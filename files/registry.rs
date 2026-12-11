//! Windows registry read helpers for Trimble Business Center.

pub const APP_KEY: &str = "Software\\Trimble\\Trimble Business Center";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Trimble Business Center";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Trimble Business Center") },
        RegValue { name: "Version",     value: String::from("v2.9.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Trimble Business Center") },
        RegValue { name: "Publisher",       value: String::from("Trimble") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Trimble Business Center\\uninstall.exe\"") },
    ]
}
