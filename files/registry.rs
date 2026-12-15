//! Windows registry read helpers for Strezov Sampling Thunder Ensemble Brass.

pub const APP_KEY: &str = "Software\\Strezov\\Strezov Sampling Thunder Ensemble Brass";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Strezov Sampling Thunder Ensemble Brass";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Strezov Sampling Thunder Ensemble Brass") },
        RegValue { name: "Version",     value: String::from("v3.9.0") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Strezov Sampling Thunder Ensemble Brass") },
        RegValue { name: "Publisher",       value: String::from("Strezov") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Strezov Sampling Thunder Ensemble Brass\\uninstall.exe\"") },
    ]
}
