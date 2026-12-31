use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub setup_url: Option<String>,
    pub release_url: String,
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    UpToDate,
    Available(UpdateInfo),
    CheckFailed,
    Downloaded(PathBuf),
    DownloadFailed,
}

fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let cleaned = tag.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = cleaned.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|s| s.split('-').next()?.parse::<u32>().ok())
        .unwrap_or(0);
    Some((major, minor, patch))
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    match (parse_semver(remote), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn parse_https_url(url: &str) -> Option<(String, String, u16)> {
    let rest = url.strip_prefix("https://")?;
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (host_port.to_string(), 443),
    };
    if host.is_empty() {
        return None;
    }
    Some((host, path.to_string(), port))
}

#[cfg(windows)]
fn https_get_bytes(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let (host, path, port) =
        parse_https_url(url).ok_or_else(|| "Invalid HTTPS URL".to_string())?;

    let ua = to_wide(&format!("FullFokus/{CURRENT_VERSION}"));
    let w_host = to_wide(&host);
    let w_path = to_wide(&path);
    let w_get = to_wide("GET");

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen failed".into());
        }

        let connect = WinHttpConnect(session, w_host.as_ptr(), port, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err("WinHttpConnect failed".into());
        }

        let request = WinHttpOpenRequest(
            connect,
            w_get.as_ptr(),
            w_path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest failed".into());
        }

        let sent = WinHttpSendRequest(request, null(), 0, null_mut(), 0, 0, 0);
        if sent == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("WinHttpSendRequest failed".into());
        }

        let recv = WinHttpReceiveResponse(request, null_mut());
        if recv == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("WinHttpReceiveResponse failed".into());
        }

        let mut status: u32 = 0;
        let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut u32 as *mut _,
            &mut status_size,
            null_mut(),
        );

        if status != 200 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(format!("HTTP {status}"));
        }

        let mut data = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(request, &mut avail) == 0 || avail == 0 {
                break;
            }
            let to_read = (avail as usize).min(64 * 1024);
            if data.len() + to_read > max_bytes {
                WinHttpCloseHandle(request);
                WinHttpCloseHandle(connect);
                WinHttpCloseHandle(session);
                return Err("Response exceeded size limit".into());
            }
            let mut buf = vec![0u8; to_read];
            let mut read: u32 = 0;
            if WinHttpReadData(
                request,
                buf.as_mut_ptr() as *mut _,
                to_read as u32,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            data.extend_from_slice(&buf[..read as usize]);
        }

        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        Ok(data)
    }
}

#[cfg(windows)]
pub fn check_latest_async(tx: Sender<UpdateEvent>) {
    thread::spawn(move || {
        let api_url = "https://api.github.com/repos/karsney/full-fokus/releases/latest";
        let Ok(bytes) = https_get_bytes(api_url, 1024 * 1024) else {
            let _ = tx.send(UpdateEvent::CheckFailed);
            return;
        };
        let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            let _ = tx.send(UpdateEvent::CheckFailed);
            return;
        };
        let Some(tag) = json.get("tag_name").and_then(|v| v.as_str()) else {
            let _ = tx.send(UpdateEvent::CheckFailed);
            return;
        };
        let release_url = json
            .get("html_url")
            .and_then(|v| v.as_str())
            .filter(|u| u.starts_with("https://github.com/karsney/full-fokus/"))
            .unwrap_or("https://github.com/karsney/full-fokus/releases/latest")
            .to_string();

        if !is_newer(tag, CURRENT_VERSION) {
            let _ = tx.send(UpdateEvent::UpToDate);
            return;
        }

        let setup_url = json
            .get("assets")
            .and_then(|a| a.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|item| {
                    let name = item.get("name")?.as_str()?;
                    let dl = item.get("browser_download_url")?.as_str()?;
                    if name.starts_with("FullFokus-Setup-")
                        && name.ends_with(".exe")
                        && dl.starts_with("https://github.com/karsney/full-fokus/releases/")
                    {
                        Some(dl.to_string())
                    } else {
                        None
                    }
                })
            });

        let version = tag.trim().trim_start_matches('v').trim_start_matches('V').to_string();
        let _ = tx.send(UpdateEvent::Available(UpdateInfo {
            version,
            setup_url,
            release_url,
        }));
    });
}

#[cfg(windows)]
pub fn download_setup_async(url: String, tx: Sender<UpdateEvent>) {
    thread::spawn(move || {
        if !url.starts_with("https://github.com/karsney/full-fokus/releases/") {
            let _ = tx.send(UpdateEvent::DownloadFailed);
            return;
        }
        let Ok(bytes) = https_get_bytes(&url, 40 * 1024 * 1024) else {
            let _ = tx.send(UpdateEvent::DownloadFailed);
            return;
        };
        if bytes.len() < 1024 || !bytes.starts_with(b"MZ") {
            let _ = tx.send(UpdateEvent::DownloadFailed);
            return;
        }
        let dest = std::env::temp_dir().join("FullFokus-Setup-Update.exe");
        let tmp = std::env::temp_dir().join("FullFokus-Setup-Update.exe.tmp");
        if std::fs::write(&tmp, &bytes).is_err() || std::fs::rename(&tmp, &dest).is_err() {
            let _ = std::fs::remove_file(&tmp);
            let _ = tx.send(UpdateEvent::DownloadFailed);
            return;
        }
        let _ = tx.send(UpdateEvent::Downloaded(dest));
    });
}

#[cfg(windows)]
pub fn launch_installer(path: &Path) {
    let _ = std::process::Command::new(path)
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/CLOSEAPPLICATIONS",
            "/SP-",
        ])
        .spawn();
}

#[cfg(windows)]
pub fn open_url(url: &str) {
    if url.starts_with("https://github.com/karsney/full-fokus/") {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
}

#[cfg(not(windows))]
pub fn check_latest_async(_tx: Sender<UpdateEvent>) {}

#[cfg(not(windows))]
pub fn download_setup_async(_url: String, _tx: Sender<UpdateEvent>) {}

#[cfg(not(windows))]
pub fn launch_installer(_path: &Path) {}

#[cfg(not(windows))]
pub fn open_url(_url: &str) {}
