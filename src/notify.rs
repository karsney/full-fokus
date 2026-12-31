#[cfg(windows)]
use directories::ProjectDirs;
#[cfg(windows)]
use serde::Deserialize;
#[cfg(windows)]
use std::fs;
#[cfg(windows)]
use std::path::PathBuf;
#[cfg(windows)]
use winreg::enums::HKEY_CURRENT_USER;
#[cfg(windows)]
use winreg::RegKey;

#[cfg(windows)]
const PUSH_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
#[cfg(windows)]
const NOTIF_SETTINGS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
#[cfg(windows)]
const VAL_TOAST_ENABLED: &str = "ToastEnabled";
#[cfg(windows)]
const VAL_NOC_TOASTS: &str = "NOC_GLOBAL_SETTING_TOASTS_ENABLED";
#[cfg(windows)]
const VAL_NOC_SOUND: &str = "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND";

#[cfg(windows)]
#[derive(Debug, Deserialize)]
struct LegacyDndBackup {
    toast_enabled: Option<u32>,
    noc_toasts: Option<u32>,
    noc_sound: Option<u32>,
}

#[cfg(windows)]
fn backup_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("com", "fullfokus", "FullFokus")?;
    Some(dirs.config_dir().join("dnd_backup.json"))
}

/// One-time recovery for users upgrading from v3.0.0 / v3.1.0 if a backup file remains.
#[cfg(windows)]
pub fn recover_if_needed() {
    let Some(path) = backup_path() else {
        return;
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return;
    };
    if let Ok(backup) = serde_json::from_str::<LegacyDndBackup>(&raw) {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let mut ok = true;
        if let Ok((push_key, _)) = hkcu.create_subkey(PUSH_KEY) {
            ok &= match backup.toast_enabled {
                Some(v) => push_key.set_value(VAL_TOAST_ENABLED, &v).is_ok(),
                None => {
                    push_key.delete_value(VAL_TOAST_ENABLED).is_ok()
                        || push_key.get_value::<u32, _>(VAL_TOAST_ENABLED).is_err()
                }
            };
        } else {
            ok = false;
        }
        if let Ok((notif_key, _)) = hkcu.create_subkey(NOTIF_SETTINGS_KEY) {
            ok &= match backup.noc_toasts {
                Some(v) => notif_key.set_value(VAL_NOC_TOASTS, &v).is_ok(),
                None => {
                    notif_key.delete_value(VAL_NOC_TOASTS).is_ok()
                        || notif_key.get_value::<u32, _>(VAL_NOC_TOASTS).is_err()
                }
            };
            ok &= match backup.noc_sound {
                Some(v) => notif_key.set_value(VAL_NOC_SOUND, &v).is_ok(),
                None => {
                    notif_key.delete_value(VAL_NOC_SOUND).is_ok()
                        || notif_key.get_value::<u32, _>(VAL_NOC_SOUND).is_err()
                }
            };
        } else {
            ok = false;
        }
        if ok {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(not(windows))]
pub fn recover_if_needed() {}

#[cfg(windows)]
pub fn open_windows_dnd_settings() {
    let _ = std::process::Command::new("explorer.exe")
        .arg("ms-settings:notifications")
        .spawn();
}

#[cfg(not(windows))]
pub fn open_windows_dnd_settings() {}
