//! Windows registry read helpers for Hofa System Tools.

pub const APP_KEY: &str = "Software\\Hofa\\Hofa System Tools";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hofa System Tools";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hofa System Tools") },
        RegValue { name: "Version",     value: String::from("v4.1.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hofa System Tools") },
        RegValue { name: "Publisher",       value: String::from("Hofa") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hofa System Tools\\uninstall.exe\"") },
    ]
}
