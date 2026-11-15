//! Windows registry read helpers for N Track Studio 10.

pub const APP_KEY: &str = "Software\\N\\N Track Studio 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\N Track Studio 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\N Track Studio 10") },
        RegValue { name: "Version",     value: String::from("v3.7.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("N Track Studio 10") },
        RegValue { name: "Publisher",       value: String::from("N") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\N Track Studio 10\\uninstall.exe\"") },
    ]
}
