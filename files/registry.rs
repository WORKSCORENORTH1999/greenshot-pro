//! Windows registry read helpers for Greenshot Pro.

pub const APP_KEY: &str = "Software\\Greenshot\\Greenshot Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Greenshot Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Greenshot Pro") },
        RegValue { name: "Version",     value: String::from("v1.4.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Greenshot Pro") },
        RegValue { name: "Publisher",       value: String::from("Greenshot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Greenshot Pro\\uninstall.exe\"") },
    ]
}
