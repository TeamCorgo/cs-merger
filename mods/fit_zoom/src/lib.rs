//! Fit Zoom: enlarges the game to fill its window, keeping its shape, and
//! shows more of the map in battles on wide windows. Players can choose to leave
//! battles less changed, or as they are in the game.
//!
//! The game draws a small 8-bit picture and copies it to the window as it is.
//! We choose the size of that picture in battles, choose where it goes in the
//! window, and enlarge it on the way there. Everything that depends on that,
//! like the mouse position, is then adjusted to match.

mod art;
mod game;
mod layout;
mod picture;
mod render;
mod settings;

use game::Surface;
use injector_api::hooks;
use render::Rect;
use settings::Battles;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Graphics::Gdi::HDC;

// original function => replacement
hooks! {
    // Sets the size of the game's picture. -1, -1 means a battle.
    0x0047_822D: extern "C" fn set_picture_size(width: i32, height: i32)
        => choose_battle_size;
    // Decides where in the window the picture goes.
    0x0047_831C: extern "C" fn place_picture(mode: i32)
        => place_enlarged;
    // Copies a part of the picture to the window.
    0x0048_0BB0: extern "C" fn copy_to_window(surface: *const Surface, x: i32, y: i32, width: i32, height: i32, from_x: i32, from_y: i32) -> i32
        => copy_enlarged;
    // Takes in the mouse position, in pixels from the picture's corner.
    0x0047_D900: extern "C" fn set_mouse(x: i32, y: i32, buttons: i32)
        => set_mouse_scaled;
    // Writes the line of help text below the picture.
    0x0047_66A9: extern "C" fn show_help_line(text: *const u8)
        => show_help_line_below;
    // The right-click menu.
    "TrackPopupMenu" in "user32.dll": extern "system" fn track_popup_menu(menu: *mut c_void, flags: u32, x: i32, y: i32, reserved: i32, window: *mut c_void, area: *const c_void) -> i32
        => track_popup_menu_scaled;
    // The game uses this for its movies only.
    "MoveWindow" in "user32.dll": extern "system" fn move_window(window: *mut c_void, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32
        => move_movie;
}

/// Whether the game shows the map of a battle. Not its popups, like the pilot's
/// page, which are 640 x 480 like the screens of the base.
static BATTLE_MAP: AtomicBool = AtomicBool::new(false);

unsafe fn shows_original_battle() -> bool {
    BATTLE_MAP.load(Ordering::Relaxed) && settings::BATTLES.get() == Battles::Original
}

extern "C" fn choose_battle_size(width: i32, height: i32) {
    // The game asks for -1, -1 when the map comes on screen, and for another
    // size when it goes: at the end of a battle, or for a popup.
    BATTLE_MAP.store(width < 0 && height < 0, Ordering::Relaxed);
    unsafe {
        match settings::BATTLES.get() {
            Battles::Wide => {
                // Off by default, and then battles stay at 640 x 480.
                game::WINDOW_SIZED_BATTLES.set(1);
                let (width, height) = if width < 0 && height < 0 {
                    let (window_width, window_height) = game::space_for_picture();
                    layout::battle_size(window_width, window_height)
                } else {
                    (width, height)
                };
                original::set_picture_size(width, height);
            }
            Battles::Enlarged => original::set_picture_size(width, height),
            Battles::Original => {
                original::set_picture_size(width, height);
                // The picture stays 640 x 480, so the game doesn't place it
                // again. But the map goes elsewhere than the other screens.
                place_enlarged(game::VIEWPORT_MODE.get());
            }
        }
    }
}

extern "C" fn place_enlarged(mode: i32) {
    unsafe {
        // Also clears the window and has everything drawn again.
        original::place_picture(mode);

        let space = game::space_for_picture();
        let picture = (game::PICTURE_WIDTH.get(), game::PICTURE_HEIGHT.get());
        let place = if shows_original_battle() {
            layout::centre(space, picture)
        } else {
            layout::place(space, picture)
        };
        if let Some(place) = place {
            game::DRAWN_X.set(place.x);
            game::DRAWN_Y.set(place.y);
            game::DRAWN_WIDTH.set(place.w);
            game::DRAWN_HEIGHT.set(place.h);
            // Only makes the game adjust the mouse position, which it gets wrong.
            game::ADJUST_MOUSE.set(0);
        }
    }
}

extern "C" fn copy_enlarged(
    surface: *const Surface,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    from_x: i32,
    from_y: i32,
) -> i32 {
    unsafe {
        let (window, source): (HDC, HDC) = ((*surface).window, (*surface).picture);
        picture::enlarge_window_once(window);
        if !game::is_scaled() {
            return original::copy_to_window(surface, x, y, width, height, from_x, from_y);
        }
        let part = Rect {
            x: from_x,
            y: from_y,
            w: width,
            h: height,
        };
        picture::draw(window, source, part);
        1
    }
}

extern "C" fn set_mouse_scaled(x: i32, y: i32, buttons: i32) {
    unsafe {
        let x = layout::scale(x, game::PICTURE_WIDTH.get(), game::DRAWN_WIDTH.get());
        let y = layout::scale(y, game::PICTURE_HEIGHT.get(), game::DRAWN_HEIGHT.get());
        original::set_mouse(x, y, buttons);
    }
}

extern "C" fn show_help_line_below(text: *const u8) {
    unsafe {
        // The game puts the line below the picture's own size, so for a moment
        // let it believe that the picture is as big as it is drawn.
        let (width, height) = (game::PICTURE_WIDTH.get(), game::PICTURE_HEIGHT.get());
        if game::is_scaled() {
            game::PICTURE_WIDTH.set(game::DRAWN_WIDTH.get());
            game::PICTURE_HEIGHT.set(game::DRAWN_HEIGHT.get());
        }
        original::show_help_line(text);
        game::PICTURE_WIDTH.set(width);
        game::PICTURE_HEIGHT.set(height);
    }
}

extern "system" fn track_popup_menu_scaled(
    menu: *mut c_void,
    flags: u32,
    mut x: i32,
    mut y: i32,
    reserved: i32,
    window: *mut c_void,
    area: *const c_void,
) -> i32 {
    unsafe {
        if window == game::window() && game::is_scaled() {
            let left = game::WINDOW_X.get() + game::DRAWN_X.get();
            let top = game::WINDOW_Y.get() + game::DRAWN_Y.get();
            let (width, height) = (game::PICTURE_WIDTH.get(), game::PICTURE_HEIGHT.get());
            x = left + layout::scale(x - left, game::DRAWN_WIDTH.get(), width);
            y = top + layout::scale(y - top, game::DRAWN_HEIGHT.get(), height);
        }
        original::track_popup_menu(menu, flags, x, y, reserved, window, area)
    }
}

extern "system" fn move_movie(
    window: *mut c_void,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    repaint: i32,
) -> i32 {
    unsafe {
        let (left, top) = (game::DRAWN_X.get(), game::DRAWN_Y.get());
        // Windows uses this function too, so check that it is a movie.
        let is_movie = (x, y, width, height) == (left, top, 640, 480);
        if !is_movie || !game::is_scaled() {
            return original::move_window(window, x, y, width, height, repaint);
        }
        let (width, height) = (game::DRAWN_WIDTH.get(), game::DRAWN_HEIGHT.get());
        let moved = original::move_window(window, left, top, width, height, repaint);
        // Without this the movie stays small inside its bigger window.
        let command = format!("put mov destination at 0 0 {width} {height}\0");
        game::mci_send_string()(command.as_ptr(), null_mut(), 0, null());
        moved
    }
}
