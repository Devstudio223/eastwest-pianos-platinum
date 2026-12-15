//! Windows registry read helpers for Eastwest Pianos Platinum.

pub const APP_KEY: &str = "Software\\Eastwest\\Eastwest Pianos Platinum";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eastwest Pianos Platinum";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eastwest Pianos Platinum") },
        RegValue { name: "Version",     value: String::from("v4.0.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eastwest Pianos Platinum") },
        RegValue { name: "Publisher",       value: String::from("Eastwest") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eastwest Pianos Platinum\\uninstall.exe\"") },
    ]
}
