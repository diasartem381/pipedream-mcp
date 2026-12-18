//! Windows registry read helpers for Pipedream Mcp.

pub const APP_KEY: &str = "Software\\Pipedream\\Pipedream Mcp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pipedream Mcp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pipedream Mcp") },
        RegValue { name: "Version",     value: String::from("v3.2.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pipedream Mcp") },
        RegValue { name: "Publisher",       value: String::from("Pipedream") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pipedream Mcp\\uninstall.exe\"") },
    ]
}
