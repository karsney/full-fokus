use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    ToggleWindow,
    ToggleRun,
    Quit,
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::mem::{size_of, zeroed};
    use std::ptr::{null, null_mut};
    use std::sync::Mutex;
    use std::thread;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_SPACE,
    };
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
        NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, PostMessageW, PostQuitMessage,
        RegisterClassW, SetForegroundWindow, TrackPopupMenu, TranslateMessage, CW_USEDEFAULT,
        MF_STRING, MSG, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP, WM_COMMAND, WM_DESTROY,
        WM_HOTKEY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW,
    };

    const WM_TRAY_ICON: u32 = WM_APP + 1;
    const WM_UPDATE_TOOLTIP: u32 = WM_APP + 2;
    const WM_EXIT_THREAD: u32 = WM_APP + 3;

    const HOTKEY_TOGGLE_ID: i32 = 1;
    const CMD_SHOW_HIDE: usize = 1001;
    const CMD_TOGGLE_RUN: usize = 1002;
    const CMD_QUIT: usize = 1003;

    struct SharedState {
        tx: Sender<TrayEvent>,
        tooltip: Mutex<String>,
        labels: Mutex<(String, String, String)>,
    }

    static SHARED: Mutex<usize> = Mutex::new(0);

    fn with_shared<R>(f: impl FnOnce(&SharedState) -> R) -> Option<R> {
        let addr = *SHARED.lock().ok()?;
        if addr == 0 {
            return None;
        }
        unsafe { Some(f(&*(addr as *const SharedState))) }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn apply_tooltip(hwnd: HWND, tip: &str) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_TIP;
        let encoded: Vec<u16> = tip.encode_utf16().take(127).collect();
        for (i, ch) in encoded.iter().enumerate() {
            nid.szTip[i] = *ch;
        }
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_HOTKEY => {
                if wparam == HOTKEY_TOGGLE_ID as usize {
                    with_shared(|st| {
                        let _ = st.tx.send(TrayEvent::ToggleRun);
                    });
                }
                0
            }
            WM_TRAY_ICON => {
                let mouse_msg = lparam as u32;
                if mouse_msg == WM_LBUTTONUP || mouse_msg == WM_LBUTTONDBLCLK {
                    with_shared(|st| {
                        let _ = st.tx.send(TrayEvent::ToggleWindow);
                    });
                } else if mouse_msg == WM_RBUTTONUP {
                    let hmenu = CreatePopupMenu();
                    if hmenu != 0 {
                        let (show_lbl, run_lbl, quit_lbl) = with_shared(|st| {
                            st.labels.lock().map(|g| g.clone()).unwrap_or_else(|_| {
                                (
                                    "Göster / Gizle".into(),
                                    "Başlat / Duraklat".into(),
                                    "Çıkış".into(),
                                )
                            })
                        })
                        .unwrap_or_else(|| {
                            (
                                "Göster / Gizle".into(),
                                "Başlat / Duraklat".into(),
                                "Çıkış".into(),
                            )
                        });

                        let w_show = to_wide(&show_lbl);
                        let w_run = to_wide(&run_lbl);
                        let w_quit = to_wide(&quit_lbl);

                        AppendMenuW(hmenu, MF_STRING, CMD_SHOW_HIDE, w_show.as_ptr());
                        AppendMenuW(hmenu, MF_STRING, CMD_TOGGLE_RUN, w_run.as_ptr());
                        AppendMenuW(hmenu, MF_STRING, CMD_QUIT, w_quit.as_ptr());

                        let mut pt: POINT = zeroed();
                        GetCursorPos(&mut pt);
                        SetForegroundWindow(hwnd);
                        TrackPopupMenu(
                            hmenu,
                            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                            pt.x,
                            pt.y,
                            0,
                            hwnd,
                            null(),
                        );
                        DestroyMenu(hmenu);
                    }
                }
                0
            }
            WM_COMMAND => {
                with_shared(|st| match wparam & 0xFFFF {
                    CMD_SHOW_HIDE => {
                        let _ = st.tx.send(TrayEvent::ToggleWindow);
                    }
                    CMD_TOGGLE_RUN => {
                        let _ = st.tx.send(TrayEvent::ToggleRun);
                    }
                    CMD_QUIT => {
                        let _ = st.tx.send(TrayEvent::Quit);
                    }
                    _ => {}
                });
                0
            }
            WM_UPDATE_TOOLTIP => {
                let tip = with_shared(|st| st.tooltip.lock().ok().map(|g| g.clone())).flatten();
                if let Some(tip) = tip {
                    apply_tooltip(hwnd, &tip);
                }
                0
            }
            WM_EXIT_THREAD => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                let mut nid: NOTIFYICONDATAW = zeroed();
                nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &nid);
                UnregisterHotKey(hwnd, HOTKEY_TOGGLE_ID);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub struct SystemTray {
        rx: Receiver<TrayEvent>,
        hwnd: isize,
        raw_ptr: *mut SharedState,
        last_tooltip: Mutex<String>,
        join: Option<thread::JoinHandle<()>>,
    }

    unsafe impl Send for SystemTray {}

    impl SystemTray {
        pub fn new() -> Self {
            let (tx, rx) = mpsc::channel::<TrayEvent>();
            let (hwnd_tx, hwnd_rx) = mpsc::channel::<isize>();

            let state_box = Box::new(SharedState {
                tx,
                tooltip: Mutex::new("Full Föküs".into()),
                labels: Mutex::new((
                    "Göster / Gizle".into(),
                    "Başlat / Duraklat".into(),
                    "Çıkış".into(),
                )),
            });
            let raw_ptr = Box::into_raw(state_box);

            if let Ok(mut g) = SHARED.lock() {
                *g = raw_ptr as usize;
            }

            let join = thread::spawn(move || unsafe {
                let hinstance = GetModuleHandleW(null());
                let class_name = to_wide("FullFokusTrayClass");
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: 0,
                    hCursor: 0,
                    hbrBackground: 0,
                    lpszMenuName: null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                let win_title = to_wide("FullFokusTray");
                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    win_title.as_ptr(),
                    0,
                    CW_USEDEFAULT,
                    CW_USEDEFAULT,
                    0,
                    0,
                    0,
                    0,
                    hinstance,
                    null(),
                );

                let _ = hwnd_tx.send(hwnd);
                if hwnd == 0 {
                    return;
                }

                RegisterHotKey(
                    hwnd,
                    HOTKEY_TOGGLE_ID,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    VK_SPACE as u32,
                );

                let mut hicon = LoadIconW(hinstance, std::ptr::dangling::<u16>());
                if hicon == 0 {
                    hicon = LoadIconW(0, 32512usize as *const u16);
                }

                let mut nid: NOTIFYICONDATAW = zeroed();
                nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.uCallbackMessage = WM_TRAY_ICON;
                nid.hIcon = hicon;
                let tip: Vec<u16> = "Full Föküs".encode_utf16().collect();
                for (i, ch) in tip.iter().enumerate() {
                    nid.szTip[i] = *ch;
                }
                Shell_NotifyIconW(NIM_ADD, &nid);

                let mut msg: MSG = zeroed();
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            });

            let hwnd = hwnd_rx.recv().unwrap_or(0);
            Self {
                rx,
                hwnd,
                raw_ptr,
                last_tooltip: Mutex::new("Full Föküs".into()),
                join: Some(join),
            }
        }

        pub fn poll_event(&self) -> Option<TrayEvent> {
            self.rx.try_recv().ok()
        }

        pub fn update_tooltip(&self, tip: &str) {
            if let Ok(mut last) = self.last_tooltip.lock() {
                if *last == tip {
                    return;
                }
                *last = tip.to_string();
            }
            with_shared(|st| {
                if let Ok(mut g) = st.tooltip.lock() {
                    *g = tip.to_string();
                }
            });
            if self.hwnd != 0 {
                unsafe {
                    PostMessageW(self.hwnd, WM_UPDATE_TOOLTIP, 0, 0);
                }
            }
        }

        pub fn update_labels(&self, show: &str, toggle: &str, quit: &str) {
            with_shared(|st| {
                if let Ok(mut g) = st.labels.lock() {
                    *g = (show.to_string(), toggle.to_string(), quit.to_string());
                }
            });
        }
    }

    impl Drop for SystemTray {
        fn drop(&mut self) {
            if self.hwnd != 0 {
                let posted = unsafe { PostMessageW(self.hwnd, WM_EXIT_THREAD, 0, 0) };
                if posted != 0 {
                    if let Some(handle) = self.join.take() {
                        let _ = handle.join();
                    }
                }
            }
            if let Ok(mut g) = SHARED.lock() {
                *g = 0;
            }
            if !self.raw_ptr.is_null() && self.join.is_none() {
                unsafe {
                    drop(Box::from_raw(self.raw_ptr));
                }
                self.raw_ptr = null_mut();
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub struct SystemTray;
    impl SystemTray {
        pub fn new() -> Self {
            Self
        }
        pub fn poll_event(&self) -> Option<TrayEvent> {
            None
        }
        pub fn update_tooltip(&self, _tip: &str) {}
        pub fn update_labels(&self, _show: &str, _toggle: &str, _quit: &str) {}
    }
}

pub use imp::SystemTray;
