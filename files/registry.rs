//! Windows registry read helpers for Adobe Character Animator.

pub const APP_KEY: &str = "Software\\Adobe\\Adobe Character Animator";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Adobe Character Animator";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Adobe Character Animator") },
        RegValue { name: "Version",     value: String::from("v3.2.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Adobe Character Animator") },
        RegValue { name: "Publisher",       value: String::from("Adobe") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Adobe Character Animator\\uninstall.exe\"") },
    ]
}
