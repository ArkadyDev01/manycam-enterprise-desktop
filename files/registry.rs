//! Windows registry read helpers for Manycam Enterprise Desktop.

pub const APP_KEY: &str = "Software\\Manycam\\Manycam Enterprise Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Manycam Enterprise Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Manycam Enterprise Desktop") },
        RegValue { name: "Version",     value: String::from("v3.4.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Manycam Enterprise Desktop") },
        RegValue { name: "Publisher",       value: String::from("Manycam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Manycam Enterprise Desktop\\uninstall.exe\"") },
    ]
}
