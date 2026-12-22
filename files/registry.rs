//! Windows registry read helpers for Liquid Sonics Seventh Heaven Professional.

pub const APP_KEY: &str = "Software\\Liquid\\Liquid Sonics Seventh Heaven Professional";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Liquid Sonics Seventh Heaven Professional";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Liquid Sonics Seventh Heaven Professional") },
        RegValue { name: "Version",     value: String::from("v3.3.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Liquid Sonics Seventh Heaven Professional") },
        RegValue { name: "Publisher",       value: String::from("Liquid") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Liquid Sonics Seventh Heaven Professional\\uninstall.exe\"") },
    ]
}
