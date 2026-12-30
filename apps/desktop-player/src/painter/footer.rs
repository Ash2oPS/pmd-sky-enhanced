//! Render once on resize. No live window, shared DC or retained GDI handle.
use super::{BACKGROUND, FOOTER_HEIGHT};
use std::{io, ptr};
use windows_sys::{Win32::Graphics::Gdi::*, core::w};

mod credits;
pub use credits::draw_options;

struct Object(HGDIOBJ);
struct Context(HDC);
impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: this object is uniquely owned. The memory DC is dropped first.
        unsafe {
            DeleteObject(self.0);
        }
    }
}
impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: local memory DC created on this thread, never shared. This
        // releases its selections before the backing bitmap and fonts drop.
        unsafe {
            DeleteDC(self.0);
        }
    }
}

fn object(handle: HGDIOBJ) -> io::Result<Object> {
    if handle.is_null() {
        Err(io::Error::other("GDI object creation failed"))
    } else {
        Ok(Object(handle))
    }
}

fn font(weight: u32) -> io::Result<Object> {
    // SAFETY: static, terminated UTF-16 family name. The returned font is
    // owned by this synchronous paint on the creating thread.
    object(unsafe {
        CreateFontW(
            -12,
            0,
            0,
            0,
            weight as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            0,
            0,
            CLEARTYPE_QUALITY.into(),
            0,
            if weight == FW_SEMIBOLD {
                w!("Segoe UI Semibold")
            } else {
                w!("Segoe UI")
            },
        )
    })
}

pub(super) fn draw(width: u16, dst: &mut [u32], game: bool) -> io::Result<()> {
    let normal = font(FW_NORMAL)?;
    let bold = font(FW_SEMIBOLD)?;
    // Keep ownership outside the DC's scope so all error paths deselect first.
    let bitmap;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: i32::from(width),
            biHeight: -i32::from(FOOTER_HEIGHT),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = ptr::null_mut();
    // SAFETY: a private memory context uses the screen format but never obtains
    // or writes a window DC. No handle or borrowed pointer escapes this call.
    let handle = unsafe { CreateCompatibleDC(ptr::null_mut()) };
    if handle.is_null() {
        return Err(io::Error::other("GDI memory context unavailable"));
    }
    let dc = Context(handle);
    // SAFETY: valid initialized BITMAPINFO and writable output pointer. No file
    // mapping. The section owns width * 28 DWORDs, top down, no row padding.
    bitmap = object(unsafe {
        CreateDIBSection(dc.0, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0)
    })?;
    let size = usize::from(width) * usize::from(FOOTER_HEIGHT);
    if bits.is_null() || dst.len() != size {
        return Err(io::Error::other("invalid footer buffer"));
    }
    dst.fill(BACKGROUND);
    // SAFETY: the unselected DIB owns size DWORDs disjoint from dst. Initialize
    // every byte, including the reserved alpha channel, before selecting it.
    unsafe {
        ptr::copy_nonoverlapping(dst.as_ptr(), bits.cast::<u32>(), size);
    }
    // SAFETY: DC and bitmap remain live on this thread for all drawing.
    if unsafe {
        SelectObject(dc.0, bitmap.0).is_null()
            || SetBkMode(dc.0, TRANSPARENT as i32) == 0
            || SetTextAlign(dc.0, TA_BASELINE) == u32::MAX
    } {
        return Err(io::Error::other("GDI footer setup failed"));
    }
    let write = |x: i32, style: &Object, color: u32, label: &str| -> io::Result<()> {
        let text: Vec<_> = label.encode_utf16().collect();
        // SAFETY: only the two local fonts are selected. TextOutW consumes
        // exactly the supplied UTF-16 units synchronously and retains none.
        if unsafe {
            SelectObject(dc.0, style.0).is_null()
                || SetTextColor(dc.0, color) == CLR_INVALID
                || TextOutW(dc.0, x, 19, text.as_ptr(), text.len() as i32) == 0
        } {
            return Err(io::Error::other("GDI shortcut drawing failed"));
        }
        Ok(())
    };
    // COLORREF uses 0x00BBGGRR. Anchors are in physical client pixels.
    let pair = |left, action, key, name| -> io::Result<()> {
        write(left, &bold, 0xd1d882, key)?;
        write(action, &normal, 0xe3dbd4, name)
    };
    let offset = if game {
        pair(10, 28, "F1", "Options")?;
        super::options::BUTTON_WIDTH
    } else {
        0
    };
    if i32::from(width) < 400 + offset {
        pair(10 + offset, 27 + offset, "F2", "Vue")?;
        pair(62 + offset, 80 + offset, "F3", "Inverser")?;
        if width >= 400 {
            pair(201, 239, "Entrée", "Valider")?;
            pair(281, 317, "Échap", "Retour")?;
        }
    } else {
        pair(10 + offset, 28 + offset, "F2", "Disposition")?;
        pair(101 + offset, 119 + offset, "F3", "Inverser")?;
        pair(175 + offset, 214 + offset, "Entrée", "Valider")?;
        pair(264 + offset, 301 + offset, "Échap", "Retour")?;
    }
    // SAFETY: this live DC is still private to the calling thread.
    if unsafe { SetTextAlign(dc.0, TA_RIGHT | TA_BASELINE) } == u32::MAX {
        return Err(io::Error::other("GDI version alignment failed"));
    }
    write(
        i32::from(width) - 10,
        &normal,
        0xcebfb1,
        &format!("v{}", crate::release()["version"].as_str().unwrap_or("?")),
    )?;
    // SAFETY: complete queued writes on this thread before reading the DIB.
    if unsafe { GdiFlush() } == 0 {
        return Err(io::Error::other("GDI flush failed"));
    }
    // SAFETY: the live bitmap retains the original initialized storage. No
    // concurrent writer exists. Normalize GDI's reserved byte to opaque alpha.
    let painted = unsafe { std::slice::from_raw_parts(bits.cast::<u32>(), size) };
    for (out, &pixel) in dst.iter_mut().zip(painted) {
        *out = pixel | 0xff00_0000;
    }
    Ok(())
}
