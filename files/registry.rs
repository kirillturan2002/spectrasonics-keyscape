//! Windows registry read helpers for Spectrasonics Keyscape.

pub const APP_KEY: &str = "Software\\Spectrasonics\\Spectrasonics Keyscape";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spectrasonics Keyscape";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spectrasonics Keyscape") },
        RegValue { name: "Version",     value: String::from("v2.1.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spectrasonics Keyscape") },
        RegValue { name: "Publisher",       value: String::from("Spectrasonics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spectrasonics Keyscape\\uninstall.exe\"") },
    ]
}
