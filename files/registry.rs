//! Windows registry read helpers for Knif Audio Knifonium.

pub const APP_KEY: &str = "Software\\Knif\\Knif Audio Knifonium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Knif Audio Knifonium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Knif Audio Knifonium") },
        RegValue { name: "Version",     value: String::from("v1.4.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Knif Audio Knifonium") },
        RegValue { name: "Publisher",       value: String::from("Knif") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Knif Audio Knifonium\\uninstall.exe\"") },
    ]
}
