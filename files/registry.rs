//! Windows registry read helpers for Meilisearch.

pub const APP_KEY: &str = "Software\\Meilisearch\\Meilisearch";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Meilisearch";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Meilisearch") },
        RegValue { name: "Version",     value: String::from("v2.6.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Meilisearch") },
        RegValue { name: "Publisher",       value: String::from("Meilisearch") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Meilisearch\\uninstall.exe\"") },
    ]
}
