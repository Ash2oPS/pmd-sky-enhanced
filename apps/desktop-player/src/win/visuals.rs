//! User-initiated external browser and read-only local art selection.
use super::Window;
use std::{io, ptr::null};
use windows_sys::{Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL, core::w};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArtFile {
    Pack,
    Zip,
}

impl ArtFile {
    pub fn open(self, path: &std::path::Path) -> io::Result<std::fs::File> {
        let valid = path.extension().is_some_and(|ext| match self {
            Self::Zip => ext.eq_ignore_ascii_case("zip"),
            Self::Pack => {
                ext.eq_ignore_ascii_case("skypack") || ext.eq_ignore_ascii_case("skysource")
            }
        });
        if !valid || !path.symlink_metadata()?.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        std::fs::File::open(path)
    }
}

impl Window {
    pub fn open_collab(&self) -> io::Result<()> {
        use windows_sys::Win32::{
            System::Com::{
                COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
            },
            UI::Shell::ShellExecuteW,
        };
        // SAFETY: the live owner and the COM apartment belong to this UI
        // thread. Both strings are static. No path, argument or callback is
        // provided by a file. Balance both S_OK and S_FALSE on this thread.
        unsafe {
            let flags = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
            if CoInitializeEx(null(), flags) < 0 {
                return Err(io::Error::other("could not initialize the system shell"));
            }
            let result = ShellExecuteW(
                self.0,
                w!("open"),
                w!("https://github.com/PMDCollab/SpriteCollab"),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
            CoUninitialize();
            if result as isize <= 32 {
                return Err(io::Error::other("could not open the system browser"));
            }
        }
        Ok(())
    }

    /// Only opened from the paused game on explicit selection. The importer
    /// receives a read handle, never the chosen name or a writable directory.
    pub fn choose_art(&self, kind: ArtFile) -> io::Result<Option<std::fs::File>> {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
        use windows_sys::Win32::UI::Controls::Dialogs::*;
        let (title, filter) = match kind {
            ArtFile::Pack => (
                w!("Choisir un pack ou une source de visuels"),
                w!("Visuels (*.skypack, *.skysource)\0*.skypack;*.skysource\0"),
            ),
            ArtFile::Zip => (
                w!("Choisir le ZIP de SpriteCollab"),
                w!("Archive ZIP (*.zip)\0*.zip\0"),
            ),
        };
        let mut path = vec![0_u16; 32_768];
        let mut picker = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.0,
            lpstrFile: path.as_mut_ptr(),
            nMaxFile: path.len() as u32,
            lpstrTitle: title,
            lpstrFilter: filter,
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
        // No callback borrows Rust data. The optional shell-allocated
        // directory survives the dialog and is freed exactly once, including
        // on failure. Resolve Downloads only on a user-initiated ZIP request.
        unsafe {
            use windows_sys::Win32::{
                System::Com::CoTaskMemFree,
                UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath},
            };
            let mut initial = std::ptr::null_mut();
            if kind == ArtFile::Zip
                && SHGetKnownFolderPath(&FOLDERID_Downloads, 0, std::ptr::null_mut(), &mut initial)
                    >= 0
            {
                picker.lpstrInitialDir = initial;
            }
            let accepted = GetOpenFileNameW(&mut picker) != 0;
            let error = if accepted { 0 } else { CommDlgExtendedError() };
            if !initial.is_null() {
                CoTaskMemFree(initial.cast());
            }
            if !accepted {
                return if error == 0 {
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
        kind.open(&path).map(Some)
    }
}
