//! Windows registry read helpers for Mobikin Doctor Ios Mac.

pub const APP_KEY: &str = "Software\\Mobikin\\Mobikin Doctor Ios Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mobikin Doctor Ios Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mobikin Doctor Ios Mac") },
        RegValue { name: "Version",     value: String::from("v4.3.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mobikin Doctor Ios Mac") },
        RegValue { name: "Publisher",       value: String::from("Mobikin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mobikin Doctor Ios Mac\\uninstall.exe\"") },
    ]
}
