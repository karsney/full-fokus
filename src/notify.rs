#[cfg(windows)]
use directories::ProjectDirs;
#[cfg(windows)]
use serde::{Deserialize, Serialize};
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
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DndBackup {
    toast_enabled: Option<u32>,
    noc_toasts: Option<u32>,
    noc_sound: Option<u32>,
}

#[cfg(windows)]
fn backup_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("com", "fullfokus", "FullFokus")?;
    Some(dirs.config_dir().join("dnd_backup.json"))
}

#[cfg(windows)]
fn apply_backup(backup: &DndBackup) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok((push_key, _)) = hkcu.create_subkey(PUSH_KEY) else {
        return false;
    };
    let Ok((notif_key, _)) = hkcu.create_subkey(NOTIF_SETTINGS_KEY) else {
        return false;
    };

    let ok1 = match backup.toast_enabled {
        Some(v) => push_key.set_value(VAL_TOAST_ENABLED, &v).is_ok(),
        None => push_key.delete_value(VAL_TOAST_ENABLED).is_ok() || push_key.get_value::<u32, _>(VAL_TOAST_ENABLED).is_err(),
    };
    let ok2 = match backup.noc_toasts {
        Some(v) => notif_key.set_value(VAL_NOC_TOASTS, &v).is_ok(),
        None => notif_key.delete_value(VAL_NOC_TOASTS).is_ok() || notif_key.get_value::<u32, _>(VAL_NOC_TOASTS).is_err(),
    };
    let ok3 = match backup.noc_sound {
        Some(v) => notif_key.set_value(VAL_NOC_SOUND, &v).is_ok(),
        None => notif_key.delete_value(VAL_NOC_SOUND).is_ok() || notif_key.get_value::<u32, _>(VAL_NOC_SOUND).is_err(),
    };
    ok1 && ok2 && ok3
}

#[cfg(windows)]
fn write_backup(backup: &DndBackup) -> bool {
    let Some(path) = backup_path() else {
        return false;
    };
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let Ok(json) = serde_json::to_string_pretty(backup) else {
        return false;
    };
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json).is_err() {
        return false;
    }
    fs::rename(&tmp, &path).is_ok()
}

#[cfg(windows)]
fn remove_backup() {
    if let Some(path) = backup_path() {
        let _ = fs::remove_file(path);
    }
}

pub struct WindowsNotificationGuard {
    muted: bool,
    #[cfg(windows)]
    backup: Option<DndBackup>,
}

impl Default for WindowsNotificationGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsNotificationGuard {
    pub fn new() -> Self {
        Self {
            muted: false,
            #[cfg(windows)]
            backup: None,
        }
    }

    #[cfg(windows)]
    pub fn recover_if_needed() {
        let Some(path) = backup_path() else {
            return;
        };
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(backup) = serde_json::from_str::<DndBackup>(&raw) {
                if apply_backup(&backup) {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }

    #[cfg(not(windows))]
    pub fn recover_if_needed() {}

    #[cfg(windows)]
    pub fn set_muted(&mut self, mute: bool) -> bool {
        if mute == self.muted {
            return true;
        }

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let Ok((push_key, _)) = hkcu.create_subkey(PUSH_KEY) else {
            return false;
        };
        let Ok((notif_key, _)) = hkcu.create_subkey(NOTIF_SETTINGS_KEY) else {
            return false;
        };

        if mute {
            let backup = DndBackup {
                toast_enabled: push_key.get_value::<u32, _>(VAL_TOAST_ENABLED).ok(),
                noc_toasts: notif_key.get_value::<u32, _>(VAL_NOC_TOASTS).ok(),
                noc_sound: notif_key.get_value::<u32, _>(VAL_NOC_SOUND).ok(),
            };
            // Refuse to mute if backup cannot be safely persisted to disk
            if !write_backup(&backup) {
                return false;
            }

            let ok1 = push_key.set_value(VAL_TOAST_ENABLED, &0u32).is_ok();
            let ok2 = notif_key.set_value(VAL_NOC_TOASTS, &0u32).is_ok();
            let ok3 = notif_key.set_value(VAL_NOC_SOUND, &0u32).is_ok();
            if ok1 || ok2 || ok3 {
                self.backup = Some(backup);
                self.muted = true;
                return true;
            }
            remove_backup();
            false
        } else {
            let restored = match self.backup.take() {
                Some(backup) => {
                    let ok = apply_backup(&backup);
                    if !ok {
                        self.backup = Some(backup);
                    }
                    ok
                }
                None => true,
            };
            if restored {
                remove_backup();
                self.muted = false;
            }
            restored
        }
    }

    #[cfg(not(windows))]
    pub fn set_muted(&mut self, _mute: bool) -> bool {
        false
    }
}

impl Drop for WindowsNotificationGuard {
    fn drop(&mut self) {
        if self.muted {
            let _ = self.set_muted(false);
        }
    }
}
