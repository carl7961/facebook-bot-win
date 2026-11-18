//! Windows registry read helpers for Facebook Bot.

pub const APP_KEY: &str = "Software\\Facebook\\Facebook Bot";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Facebook Bot";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Facebook Bot") },
        RegValue { name: "Version",     value: String::from("v2.9.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Facebook Bot") },
        RegValue { name: "Publisher",       value: String::from("Facebook") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Facebook Bot\\uninstall.exe\"") },
    ]
}
