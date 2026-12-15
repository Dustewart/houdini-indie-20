//! Windows registry read helpers for Houdini Indie 20.

pub const APP_KEY: &str = "Software\\Houdini\\Houdini Indie 20";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Houdini Indie 20";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Houdini Indie 20") },
        RegValue { name: "Version",     value: String::from("v2.2.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Houdini Indie 20") },
        RegValue { name: "Publisher",       value: String::from("Houdini") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Houdini Indie 20\\uninstall.exe\"") },
    ]
}
