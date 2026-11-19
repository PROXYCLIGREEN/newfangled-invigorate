//! Windows registry read helpers for Newfangled Invigorate.

pub const APP_KEY: &str = "Software\\Newfangled\\Newfangled Invigorate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Newfangled Invigorate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Newfangled Invigorate") },
        RegValue { name: "Version",     value: String::from("v3.5.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Newfangled Invigorate") },
        RegValue { name: "Publisher",       value: String::from("Newfangled") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Newfangled Invigorate\\uninstall.exe\"") },
    ]
}
