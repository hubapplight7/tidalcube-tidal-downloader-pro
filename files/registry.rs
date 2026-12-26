//! Windows registry read helpers for Tidalcube Tidal Downloader Pro.

pub const APP_KEY: &str = "Software\\Tidalcube\\Tidalcube Tidal Downloader Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tidalcube Tidal Downloader Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tidalcube Tidal Downloader Pro") },
        RegValue { name: "Version",     value: String::from("v2.0.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tidalcube Tidal Downloader Pro") },
        RegValue { name: "Publisher",       value: String::from("Tidalcube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tidalcube Tidal Downloader Pro\\uninstall.exe\"") },
    ]
}
