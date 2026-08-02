use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, GetWindowRect};
use windows::Win32::Foundation::{HWND, HANDLE, CloseHandle, RECT};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, PROCESS_NAME_WIN32};

use super::raw::RawObservation;

pub struct WindowObserver {
    last_title: String,
    last_app: String,
}

impl WindowObserver {
    pub fn new() -> Self {
        Self {
            last_title: String::new(),
            last_app: String::new(),
        }
    }

    pub fn start(mut self, tx: Sender<RawObservation>) {
        thread::Builder::new()
            .name("window-observer".to_string())
            .spawn(move || {
                loop {
                    self.tick(&tx);
                    thread::sleep(Duration::from_secs(2));
                }
            })
            .expect("failed to spawn window observer thread");
    }

    fn tick(&mut self, tx: &Sender<RawObservation>) {
        unsafe {
            let hwnd: HWND = GetForegroundWindow();
            if hwnd.0.is_null() {
                return;
            }

            let mut title_buf = [0u16; 512];
            let len = GetWindowTextW(hwnd, &mut title_buf);
            let title = if len > 0 {
                String::from_utf16_lossy(&title_buf[..len as usize])
            } else {
                String::new()
            };

            let mut process_id = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut process_id));

            let mut app_name = String::new();
            if process_id != 0 {
                if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) {
                    let mut path_buf = [0u16; 1024];
                    let mut path_len = 1024;
                    if QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, windows::core::PWSTR::from_raw(path_buf.as_mut_ptr()), &mut path_len).is_ok() {
                        let full_path = String::from_utf16_lossy(&path_buf[..path_len as usize]);
                        app_name = std::path::Path::new(&full_path)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                    }
                    let _ = CloseHandle(handle);
                }
            }

            let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            let _ = GetWindowRect(hwnd, &mut rect);

            if !title.is_empty() && (title != self.last_title || app_name != self.last_app) && title != "Desktop AI Pet" {
                self.last_title = title.clone();
                self.last_app = app_name.clone();
                let _ = tx.send(RawObservation::ActiveWindowChanged {
                    title,
                    app_name,
                    window_x: rect.left,
                    window_y: rect.top,
                    window_width: rect.right - rect.left,
                    window_height: rect.bottom - rect.top,
                });
            }
        }
    }
}
