//! Windows registry read helpers for Fabfilter Pro R.

pub const APP_KEY: &str = "Software\\Fabfilter\\Fabfilter Pro R";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fabfilter Pro R";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fabfilter Pro R") },
        RegValue { name: "Version",     value: String::from("v4.3.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fabfilter Pro R") },
        RegValue { name: "Publisher",       value: String::from("Fabfilter") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fabfilter Pro R\\uninstall.exe\"") },
    ]
}
