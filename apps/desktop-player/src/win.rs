//! The UI thread owns both HWNDs. No callback captures a Rust reference.
//! The procedure only forwards notifications, even during synchronous reentry.
use sky_core::input::Phase;
use std::{
    io,
    ptr::{null, null_mut},
    sync::OnceLock,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Threading::{
        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, SYNCHRONIZATION_SYNCHRONIZE,
        SetWaitableTimer, TIMER_MODIFY_STATE,
    },
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};

const CLASS: *const u16 = w!("SkyLocalScreens");
const REDRAW: u32 = WM_APP + 1;
const CLOSE: u32 = WM_APP + 2;
const LOST: u32 = WM_APP + 3;
const CANCEL: u32 = WM_APP + 4;
const CHANGED: u32 = WM_APP + 5;
const STYLE: u32 = WS_OVERLAPPEDWINDOW;
const EXTENDED: u32 = WS_EX_LAYERED;

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: user32 dispatches these messages on the registering thread.
    // WM_GETMINMAXINFO lends its writable structure only for this callback.
    // User data stores two integer dimensions, never a pointer. No allocation,
    // indexing, user callback or unwinding crosses the ABI.
    unsafe {
        let signal = match msg {
            WM_CLOSE => CLOSE,
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                ValidateRect(hwnd, null());
                REDRAW
            }
            WM_SIZE | WM_DPICHANGED => CHANGED,
            WM_KILLFOCUS => LOST,
            WM_CAPTURECHANGED | WM_CANCELMODE => CANCEL,
            WM_GETMINMAXINFO if l != 0 => {
                let min = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
                if min != 0 {
                    let info = l as *mut MINMAXINFO;
                    (*info).ptMinTrackSize.x = (min & 65535) as i32;
                    (*info).ptMinTrackSize.y = ((min >> 16) & 65535) as i32;
                }
                return 0;
            }
            _ => return DefWindowProcW(hwnd, msg, w, l),
        };
        PostMessageW(hwnd, signal, 0, 0);
        0
    }
}

fn register() -> io::Result<()> {
    static CLASS_ID: OnceLock<u16> = OnceLock::new();
    // SAFETY: the module and class name remain valid for process lifetime.
    // The local class descriptor is borrowed only during registration.
    let id = CLASS_ID.get_or_init(|| unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: GetModuleHandleW(null()),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: CLASS,
            ..Default::default()
        })
    });
    if *id == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub struct Window(HWND);
impl Window {
    pub fn new(secondary: bool) -> io::Result<Self> {
        register()?;
        let title = if secondary {
            w!("Sky Player · 2")
        } else {
            w!("Sky Player")
        };
        // SAFETY: static class/title, no retained creation data, no parent.
        // Creation is hidden. Drop runs on this thread because HWND is !Send.
        let hwnd = unsafe {
            CreateWindowExW(
                EXTENDED,
                CLASS,
                title,
                STYLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                640,
                480,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        if hwnd.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(hwnd))
        }
    }

    pub fn size(&self) -> Option<(u16, u16)> {
        let mut r = RECT::default();
        // SAFETY: valid owned HWND, synchronous write to a local RECT.
        if unsafe { IsIconic(self.0) != 0 || GetClientRect(self.0, &mut r) == 0 } {
            return None;
        }
        Some((r.right.try_into().ok()?, r.bottom.try_into().ok()?))
    }

    pub fn active(&self) -> bool {
        // SAFETY: compare identity only, never inspect another window.
        unsafe { GetForegroundWindow() == self.0 && IsIconic(self.0) == 0 }
    }

    pub fn show(&self, activate: bool) {
        // SAFETY: calls use only the window owned by the UI thread.
        unsafe {
            ShowWindow(self.0, if activate { SW_SHOW } else { SW_SHOWNOACTIVATE });
        }
    }

    /// Only opened from the paused game on explicit selection. The importer
    /// receives a read handle, never the chosen name or a writable directory.
    pub fn choose_art(&self) -> io::Result<Option<std::fs::File>> {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
        use windows_sys::Win32::UI::Controls::Dialogs::*;
        let mut path = vec![0_u16; 32_768];
        let mut picker = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.0,
            lpstrFile: path.as_mut_ptr(),
            nMaxFile: path.len() as u32,
            lpstrTitle: w!("Choisir un pack ou une source de visuels"),
            lpstrFilter: w!("Visuels (*.skypack, *.skysource)\0*.skypack;*.skysource\0"),
            nFilterIndex: 1,
            Flags: OFN_FILEMUSTEXIST
                | OFN_EXPLORER
                | OFN_NOCHANGEDIR
                | OFN_DONTADDTORECENT
                | OFN_HIDEREADONLY,
            ..Default::default()
        };
        // SAFETY: the owner is alive on its creating UI thread. The two
        // strings are static, the filter is double-terminated, and the
        // writable UTF-16 buffer stays exclusive until the dialog returns.
        // No callback borrows Rust data. The error belongs to this thread.
        unsafe {
            if GetOpenFileNameW(&mut picker) == 0 {
                return if CommDlgExtendedError() == 0 {
                    Ok(None)
                } else {
                    Err(io::Error::other("could not select artwork"))
                };
            }
        }
        let n = path
            .iter()
            .position(|&w| w == 0)
            .ok_or(io::ErrorKind::InvalidInput)?;
        let path = PathBuf::from(OsString::from_wide(&path[..n]));
        if !path.extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("skypack") || ext.eq_ignore_ascii_case("skysource")
        }) || !path.symlink_metadata()?.is_file()
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        std::fs::File::open(path).map(Some)
    }

    pub fn opacity(&self, alpha: u8) {
        // SAFETY: the handle is a live top-level layered window.
        unsafe {
            SetLayeredWindowAttributes(self.0, 0, alpha, LWA_ALPHA);
        }
    }

    pub fn fit(&self, minimum: (u16, u16), scale: u16, split: Option<bool>) -> io::Result<()> {
        // SAFETY: monitor and DPI queries do not retain the local descriptor
        // or rectangles. The window is borrowed exclusively on the UI thread.
        unsafe {
            let monitor = MonitorFromWindow(self.0, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return Err(io::Error::last_os_error());
            }
            let area = info.rcWork;
            let (w, h) = (area.right - area.left, area.bottom - area.top);
            let outer = |s: u16| -> io::Result<(i32, i32)> {
                let mut r = RECT {
                    right: i32::from(minimum.0) * i32::from(s),
                    bottom: i32::from(minimum.1) * i32::from(s) + 28,
                    ..Default::default()
                };
                if AdjustWindowRectExForDpi(&mut r, STYLE, 0, EXTENDED, GetDpiForWindow(self.0))
                    == 0
                {
                    return Err(io::Error::last_os_error());
                }
                Ok((r.right - r.left, r.bottom - r.top))
            };
            let (mw, mh) = outer(1)?;
            SetWindowLongPtrW(self.0, GWLP_USERDATA, mw as isize | (mh as isize) << 16);
            let mut factor = scale.max(1);
            let cols = if split.is_some() { 2 } else { 1 };
            let (width, height) = loop {
                let size = outer(factor)?;
                if factor == 1 || (size.0 * cols <= w && size.1 <= h) {
                    break size;
                }
                factor -= 1;
            };
            let x = area.left
                + (w - width * cols).max(0) / 2
                + if split == Some(true) { width } else { 0 };
            let y = area.top + (h - height).max(0) / 2;
            if IsZoomed(self.0) != 0 {
                ShowWindow(self.0, SW_RESTORE);
            }
            if SetWindowPos(
                self.0,
                null_mut(),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_NOZORDER,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }

    pub fn present(&self, size: (u16, u16), pixels: &[u32]) -> io::Result<()> {
        let (w, h) = (i32::from(size.0), i32::from(size.1));
        if w == 0 || h == 0 || pixels.len() != usize::from(size.0) * usize::from(size.1) {
            return Err(io::Error::other("invalid frame extent"));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: the synchronous blit borrows exactly w*h tightly packed
        // 32-bit pixels. The borrowed DC is released on this same thread.
        unsafe {
            let dc = GetDC(self.0);
            if dc.is_null() {
                return Err(io::Error::last_os_error());
            }
            let rows = StretchDIBits(
                dc,
                0,
                0,
                w,
                h,
                0,
                0,
                w,
                h,
                pixels.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ReleaseDC(self.0, dc);
            if rows == -1 {
                return Err(io::Error::other("display blit failed"));
            }
        }
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: sole owner on the creating thread; WM_CLOSE is deferred.
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Close,
    Lost,
    Redraw,
    Resize,
    Cycle,
    Swap,
    Key(isize, bool),
    MenuKey(u32),
    Character(char),
    Wheel(i32),
    Mouse(Phase<(i32, i32)>),
}

pub fn next(primary: &Window, secondary: Option<&Window>) -> Option<(usize, Event)> {
    read_event(primary, secondary, None)
}

pub fn selection(primary: &Window, editing: bool) -> Option<Event> {
    read_event(primary, None, Some(editing)).map(|(_, event)| event)
}

pub fn utc_offset_minutes() -> i32 {
    use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    let mut zone = TIME_ZONE_INFORMATION::default();
    // SAFETY: kernel32 fills this owned, aligned struct synchronously.
    // The returned bias is minutes from local to UTC, not the reverse.
    let extra = match unsafe { GetTimeZoneInformation(&mut zone) } {
        0 => 0,
        1 => zone.StandardBias,
        2 => zone.DaylightBias,
        _ => return 0,
    };
    zone.Bias.saturating_add(extra).saturating_neg()
}

fn read_event(
    primary: &Window,
    secondary: Option<&Window>,
    menu: Option<bool>,
) -> Option<(usize, Event)> {
    let mut m = MSG::default();
    // SAFETY: process only messages from the UI thread. user32 lends the
    // arguments through DispatchMessage. Nothing references them afterwards.
    unsafe {
        for _ in 0..128 {
            if PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) == 0 {
                return None;
            }
            if m.message == WM_QUIT {
                return Some((0, Event::Close));
            }
            let index = if m.hwnd == primary.0 {
                0
            } else if secondary.is_some_and(|s| s.0 == m.hwnd) {
                1
            } else {
                DispatchMessageW(&m);
                continue;
            };
            let pt = (m.lParam as i16 as i32, (m.lParam >> 16) as i16 as i32);
            let event = match m.message {
                CLOSE => Event::Close,
                REDRAW => Event::Redraw,
                LOST => Event::Lost,
                CHANGED => Event::Resize,
                CANCEL => Event::Mouse(Phase::Cancel),
                WM_KEYDOWN if matches!(m.wParam, 0x71 | 0x72) => {
                    if m.lParam & (1 << 30) != 0 {
                        continue;
                    }
                    if m.wParam == 0x71 {
                        Event::Cycle
                    } else {
                        Event::Swap
                    }
                }
                WM_KEYDOWN if menu.is_some() => {
                    // The native layout and its dead keys belong to the OS.
                    // Never translate game controls into the next name field.
                    if menu == Some(true) && !matches!(m.wParam, 8 | 13 | 27 | 46) {
                        TranslateMessage(&m);
                    }
                    if m.lParam & (1 << 30) != 0 && !matches!(m.wParam, 8 | 37..=40 | 46) {
                        continue;
                    }
                    Event::MenuKey(m.wParam as u32)
                }
                WM_CHAR if menu == Some(true) => {
                    let Some(c) = char::from_u32(m.wParam as u32).filter(|c| !c.is_control())
                    else {
                        continue;
                    };
                    Event::Character(c)
                }
                WM_MOUSEWHEEL if menu.is_some() => {
                    Event::Wheel(-i32::from((m.wParam >> 16) as i16))
                }
                WM_KEYDOWN | WM_KEYUP => Event::Key(m.lParam, m.message == WM_KEYDOWN),
                WM_LBUTTONDOWN => {
                    SetCapture(m.hwnd);
                    Event::Mouse(Phase::Down(pt))
                }
                WM_MOUSEMOVE if m.wParam & 1 != 0 => Event::Mouse(Phase::Move(pt)),
                WM_LBUTTONUP => {
                    if GetCapture() == m.hwnd {
                        ReleaseCapture();
                    }
                    Event::Mouse(Phase::Up(pt))
                }
                _ => {
                    DispatchMessageW(&m);
                    continue;
                }
            };
            return Some((index, event));
        }
    }
    None
}

/// One local one-shot timer. Never change the system clock resolution.
pub struct Wake(HANDLE);

impl Wake {
    pub fn new() -> Self {
        // SAFETY: unnamed process-local handle, no shared security descriptor.
        // Older versions of Windows can refuse this flag, hence the fallback.
        Self(unsafe {
            CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                SYNCHRONIZATION_SYNCHRONIZE | TIMER_MODIFY_STATE,
            )
        })
    }

    pub fn wait(&self, ns: u64) {
        if ns == 0 {
            return;
        }
        let relative = -(ns.div_ceil(100) as i64);
        let ms = ns.div_ceil(1_000_000).min(100) as u32;
        // SAFETY: the owner holds the handle across both synchronous calls.
        // The relative deadline is copied on entry. No callback, wake request
        // or ownership transfer. New messages always interrupt the wait.
        unsafe {
            if !self.0.is_null() && SetWaitableTimer(self.0, &relative, 0, None, null(), 0) != 0 {
                MsgWaitForMultipleObjectsEx(1, &self.0, ms + 5, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            } else {
                MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
        }
    }
}

impl Drop for Wake {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the UI thread is no longer waiting and owns the only handle.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
