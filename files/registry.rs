//! Windows registry read helpers for Soft Perfect Switch Port Mapper Pro.

pub const APP_KEY: &str = "Software\\Soft\\Soft Perfect Switch Port Mapper Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soft Perfect Switch Port Mapper Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soft Perfect Switch Port Mapper Pro") },
        RegValue { name: "Version",     value: String::from("v1.9.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soft Perfect Switch Port Mapper Pro") },
        RegValue { name: "Publisher",       value: String::from("Soft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soft Perfect Switch Port Mapper Pro\\uninstall.exe\"") },
    ]
}
