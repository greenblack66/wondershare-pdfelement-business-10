//! Windows registry read helpers for Wondershare Pdfelement Business 10.

pub const APP_KEY: &str = "Software\\Wondershare\\Wondershare Pdfelement Business 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wondershare Pdfelement Business 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wondershare Pdfelement Business 10") },
        RegValue { name: "Version",     value: String::from("v2.0.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wondershare Pdfelement Business 10") },
        RegValue { name: "Publisher",       value: String::from("Wondershare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wondershare Pdfelement Business 10\\uninstall.exe\"") },
    ]
}
