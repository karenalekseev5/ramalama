//! Windows registry read helpers for Ramalama.

pub const APP_KEY: &str = "Software\\Ramalama\\Ramalama";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ramalama";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ramalama") },
        RegValue { name: "Version",     value: String::from("v2.7.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ramalama") },
        RegValue { name: "Publisher",       value: String::from("Ramalama") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ramalama\\uninstall.exe\"") },
    ]
}
