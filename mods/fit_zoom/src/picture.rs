//! Gets the game's picture from Windows, and the enlarged one to the window.

use crate::art::Source;
use crate::game;
use crate::render::{render, Rect, Target};
use crate::settings::LOOK;
use std::cell::{Cell, RefCell};
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use std::slice;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

thread_local! {
    static ENLARGED: RefCell<Option<Enlarged>> = const { RefCell::new(None) };
    static WINDOW_DONE: Cell<bool> = const { Cell::new(false) };
}

/// A bitmap for the enlarged picture.
struct Enlarged {
    dc: HDC,
    bitmap: HBITMAP,
    /// What was selected in `dc` before. Needed to free it.
    previous: HGDIOBJ,
    pixels: *mut u32,
    width: i32,
    height: i32,
}

/// Enlarges the changed `part` of the game's picture and copies it to the window.
pub unsafe fn draw(window: HDC, picture: HDC, part: Rect) {
    let (width, height) = (game::DRAWN_WIDTH.get(), game::DRAWN_HEIGHT.get());
    let drawn = ENLARGED.with_borrow_mut(|enlarged| {
        if !matches!(enlarged, Some(e) if e.width == width && e.height == height) {
            // Frees the old one first.
            *enlarged = None;
            *enlarged = Enlarged::new(window, width, height);
        }
        let source = read_source(picture)?;
        enlarged.as_mut()?.draw(window, picture, &source, part);
        Some(())
    });
    if drawn.is_none() {
        // Let Windows do it, which is slower and always sharp.
        SetStretchBltMode(window, COLORONCOLOR);
        StretchBlt(
            window,
            game::DRAWN_X.get(),
            game::DRAWN_Y.get(),
            width,
            height,
            picture,
            0,
            0,
            game::PICTURE_WIDTH.get(),
            game::PICTURE_HEIGHT.get(),
            SRCCOPY,
        );
    }
}

impl Enlarged {
    unsafe fn new(window: HDC, width: i32, height: i32) -> Option<Self> {
        let dc = CreateCompatibleDC(window);
        if dc.is_null() {
            return None;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height; // The top line comes first.
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut pixels = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        if bitmap.is_null() || pixels.is_null() {
            DeleteDC(dc);
            return None;
        }
        Some(Self {
            dc,
            bitmap,
            previous: SelectObject(dc, bitmap),
            pixels: pixels.cast(),
            width,
            height,
        })
    }

    unsafe fn draw(&mut self, window: HDC, picture: HDC, source: &Source, part: Rect) {
        // Every time, because the game animates its colours.
        let palette = read_palette(picture);
        // Windows may still be busy with either picture.
        GdiFlush();
        let size = self.width as usize * self.height as usize;
        let mut target = Target {
            pixels: slice::from_raw_parts_mut(self.pixels, size),
            width: self.width,
            height: self.height,
        };
        let [bar, column] = source.also_changed(part);
        for part in [Some(part), bar, column].into_iter().flatten() {
            if let Some(r) = render(source, &palette, &mut target, part, LOOK.get()) {
                let (x, y) = (game::DRAWN_X.get() + r.x, game::DRAWN_Y.get() + r.y);
                BitBlt(window, x, y, r.w, r.h, self.dc, r.x, r.y, SRCCOPY);
            }
        }
    }
}

impl Drop for Enlarged {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// The game's picture, or `None` if it isn't the 8-bit bitmap we expect.
unsafe fn read_source(picture: HDC) -> Option<Source<'static>> {
    let (width, height) = (game::PICTURE_WIDTH.get(), game::PICTURE_HEIGHT.get());
    let bitmap = GetCurrentObject(picture, OBJ_BITMAP as u32);
    let mut section: DIBSECTION = zeroed();
    let size = size_of::<DIBSECTION>() as i32;
    if GetObjectW(bitmap, size, (&raw mut section).cast()) != size {
        return None;
    }
    let info = section.dsBm;
    let usable = info.bmBitsPixel == 8 && !info.bmBits.is_null();
    if !usable || width < 1 || height < 1 || info.bmWidth < width || info.bmHeight < height {
        return None;
    }
    let (stride, lines) = (info.bmWidthBytes as usize, info.bmHeight as usize);
    Some(Source {
        pixels: slice::from_raw_parts(info.bmBits.cast(), stride * lines),
        stride,
        bottom_up: section.dsBmih.biHeight > 0,
        lines,
        width,
        height,
    })
}

unsafe fn read_palette(picture: HDC) -> [u32; 256] {
    let mut colours: [RGBQUAD; 256] = zeroed();
    // Colours that the picture doesn't have stay black.
    GetDIBColorTable(picture, 0, 256, colours.as_mut_ptr());
    colours.map(|c| u32::from_be_bytes([0, c.rgbRed, c.rgbGreen, c.rgbBlue]))
}

/// The first time, makes the game's window as big as fits on the screen in
/// 4:3, but at most 3/4 of the screen's width. Not in full-screen mode.
pub unsafe fn enlarge_window_once(dc: HDC) {
    if WINDOW_DONE.get() {
        return;
    }
    let window = WindowFromDC(dc);
    if window.is_null() {
        return;
    }
    WINDOW_DONE.set(true);
    let style = GetWindowLongW(window, GWL_STYLE) as u32;
    let mut screen: RECT = zeroed();
    let mut inside: RECT = zeroed();
    if style & WS_THICKFRAME == 0
        || SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut screen).cast(), 0) == 0
        || GetClientRect(window, &mut inside) == 0
    {
        return;
    }
    let (screen_width, screen_height) = (screen.right - screen.left, screen.bottom - screen.top);
    let unit = (screen_width * 3 / 16).min(screen_height / 4);
    let mut outside = RECT {
        left: 0,
        top: 0,
        right: 4 * unit,
        bottom: 3 * unit,
    };
    if outside.right <= inside.right || outside.bottom <= inside.bottom {
        return;
    }
    let extended = GetWindowLongW(window, GWL_EXSTYLE) as u32;
    if AdjustWindowRectEx(&mut outside, style, 1, extended) == 0 {
        return;
    }
    let (width, height) = (outside.right - outside.left, outside.bottom - outside.top);
    SetWindowPos(
        window,
        null_mut(),
        screen.left + (screen_width - width) / 2,
        screen.top + (screen_height - height) / 2,
        width,
        height,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
}
