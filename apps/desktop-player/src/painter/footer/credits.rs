//! Render only names outside the game's font, once on credit page changes.
use super::{Context, object};
use sky_nds::selection::options::{Page, Panel};
use std::ptr;
use windows_sys::{
    Win32::{Foundation::RECT, Graphics::Gdi::*},
    core::w,
};

const W: usize = 1008;
const H: usize = 72;

pub fn draw_options(panel: &mut Panel, focus: u8, page: Page<'_>) {
    let lines = match &page {
        Page::Credits { lines, .. } => Some(*lines),
        _ => None,
    };
    panel.draw(focus, page);
    if let Some(lines) = lines {
        for (index, line) in lines.iter().take(5).enumerate() {
            if line
                .chars()
                .any(|c| !matches!(c,' '..='~'|'¡'..='ÿ'|'œ'|'Œ'|'Ÿ'|'’'|'‘'))
                && let Some(pixels) = raster(line)
            {
                panel.credit_strip(index, &pixels);
            }
        }
    }
}

fn raster(name: &str) -> Option<Vec<u32>> {
    if name.is_empty() || name.chars().count() > 31 || name.chars().any(char::is_control) {
        return None;
    }
    let text: Vec<_> = name.encode_utf16().collect();
    let size = (996 / name.chars().count()).min(49) as i32;
    let family = if name
        .chars()
        .any(|c| matches!(c,'\u{3040}'..='\u{30ff}'|'\u{3400}'..='\u{9fff}'))
    {
        w!("Yu Gothic UI")
    } else {
        w!("Segoe UI")
    };
    // SAFETY: a static, terminated UTF-16 family name, selected into a local
    // memory DC only. Drop order restores the selections before object deletion.
    let font = object(unsafe {
        CreateFontW(
            -size,
            0,
            0,
            0,
            FW_SEMIBOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            0,
            0,
            ANTIALIASED_QUALITY.into(),
            0,
            family,
        )
    })
    .ok()?;
    let bitmap;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: W as i32,
            biHeight: -(H as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: no window or borrowed context. This thread owns the new DC
    // until the function returns, including on all failure branches.
    let handle = unsafe { CreateCompatibleDC(ptr::null_mut()) };
    if handle.is_null() {
        return None;
    }
    let dc = Context(handle);
    let mut bits = ptr::null_mut();
    // SAFETY: initialized, positive bounded dimensions and a writable output
    // pointer. This unshared top-down DIB contains exactly W * H DWORDs.
    bitmap = object(unsafe {
        CreateDIBSection(dc.0, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0)
    })
    .ok()?;
    if bits.is_null() {
        return None;
    }
    // SAFETY: the unselected DIB owns this whole buffer, the font and bitmap
    // outlive the private DC, and no drawing call retains any Rust pointer.
    unsafe {
        ptr::write_bytes(bits.cast::<u32>(), 0x21, W * H);
        if SelectObject(dc.0, bitmap.0).is_null()
            || SelectObject(dc.0, font.0).is_null()
            || SetBkMode(dc.0, TRANSPARENT as i32) == 0
        {
            return None;
        }
    }
    for (dy, color) in [(3, 0x080808), (0, 0xffffff)] {
        let mut area = RECT {
            left: 3,
            top: dy,
            right: W as i32 - 3,
            bottom: H as i32 - 3 + dy,
        };
        // SAFETY: the count in UTF-16 units is bounded by 62. The static
        // formatting flags do not modify text, and the rect is local.
        if unsafe {
            SetTextColor(dc.0, color) == CLR_INVALID
                || DrawTextW(
                    dc.0,
                    text.as_ptr(),
                    text.len() as i32,
                    &mut area,
                    DT_NOPREFIX | DT_SINGLELINE | DT_VCENTER | DT_LEFT,
                ) == 0
        } {
            return None;
        }
    }
    // SAFETY: complete this thread's GDI work before reading the live DIB.
    if unsafe { GdiFlush() } == 0 {
        return None;
    }
    // SAFETY: the bitmap is still owned and cannot have a concurrent writer.
    // Copy out while it lives. Ignore GDI's undefined alpha byte.
    let pixels = unsafe { std::slice::from_raw_parts(bits.cast::<u32>(), W * H) };
    Some(pixels.iter().map(|&v| v | 0xff00_0000).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_text_draws_distinct_names_without_a_visible_window() {
        let a = raster("月").unwrap();
        let b = raster("Éclair 月").unwrap();
        let c = raster("Искра").unwrap();
        assert!(a != b && a != c && a != raster("?").unwrap());
        for buffer in [a, b, c] {
            assert!(buffer.iter().any(|&v| v & 0xff > 200));
            assert!(buffer.iter().all(|v| v >> 24 == 255))
        }
        assert!(raster(&"a".repeat(32)).is_none());
        assert!(raster("bad\nname").is_none());
    }
}
