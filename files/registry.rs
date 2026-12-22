//! Windows registry read helpers for Marqo.

pub const APP_KEY: &str = "Software\\Marqo\\Marqo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Marqo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Marqo") },
        RegValue { name: "Version",     value: String::from("v3.8.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Marqo") },
        RegValue { name: "Publisher",       value: String::from("Marqo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Marqo\\uninstall.exe\"") },
    ]
}
