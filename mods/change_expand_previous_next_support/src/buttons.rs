//! The < and > buttons in Herc Upgrade, which switch to the previous and next
//! Herc like the , and . keys.
//!
//! They are the battle panel's buttons for the previous and next unit: the
//! game's own pixel buttons, with their images from `simgui.bmx`. The screen
//! has a table of 98 controls, which the game draws, hit-tests and passes the
//! mouse to. While the screen is open, it uses a copy of that table with our
//! two buttons at the end.

use crate::game::{self, HercUpgradeScreen};
use crate::{original, settings};
use std::ffi::{c_void, CStr};
use std::mem::transmute;
use std::ptr::{addr_of_mut, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};

/// The screen's own table of controls, and how many there are.
const GAME_CONTROLS: usize = 0x0048_ED3C;
const GAME_CONTROL_COUNT: usize = 0x62;
const CONTROL_COUNT: usize = GAME_CONTROL_COUNT + BUTTONS.len();

/// The buttons go to the right of the game's column of buttons (Repair, Sell,
/// Done and Cancel, each 65 x 20 at x 264), level with Done and Cancel.
const COLUMN_RIGHT: i32 = 264 + 65;
const GAP_AFTER_COLUMN: i32 = 3;
const GAP_BETWEEN: i32 = 2;
/// Done is at y 429 and Cancel ends at y 471. The buttons are centred on that.
const DONE_TOP: i32 = 429;
const DONE_AND_CANCEL_HEIGHT: i32 = 42;

struct Button {
    /// The button's image in `simgui.bmx`.
    image: i32,
    step: i32,
    status: &'static CStr,
    help: &'static CStr,
}

const BUTTONS: [Button; 2] = [
    Button {
        image: 0x7F,
        step: -1,
        status: c"Previous HERC (,)",
        help: c"Previous HERC\n\nShows the Herc before this one in your fleet. Your changes to this Herc are kept, as Done keeps them.\n\nShortcut: , (comma)",
    },
    Button {
        image: 0x82,
        step: 1,
        status: c"Next HERC (.)",
        help: c"Next HERC\n\nShows the Herc after this one in your fleet. Your changes to this Herc are kept, as Done keeps them.\n\nShortcut: . (period)",
    },
];

/// A pixel button of the game (0x2C bytes), which `InitPixelHitButton` fills in.
#[repr(C, align(4))]
struct PixelButton([u8; 0x2C]);

static mut CONTROLS: [PixelButton; 2] = [PixelButton([0; 0x2C]), PixelButton([0; 0x2C])];
static mut TABLE: [*mut u8; CONTROL_COUNT] = [null_mut(); CONTROL_COUNT];

/// The methods of the game's pixel buttons, except that the two that look at
/// the button's image use the images of `simgui.bmx`.
#[repr(transparent)]
struct Methods([*const (); 5]);

// Only addresses of code, which never change.
unsafe impl Sync for Methods {}

static METHODS: Methods = Methods([
    0x0041_235C as *const (), // Destroys the button.
    0x0045_3A00 as *const (), // ResetPixelHitButton
    draw as extern "C" fn(*mut u8, u32) as *const (),
    0x0045_3A10 as *const (), // HandlePixelHitButtonInput
    hit_test as extern "C" fn(*mut u8, *const c_void) -> u32 as *const (),
]);

/// The images of `simgui.bmx`, loaded the first time they are needed. The Herc
/// Bay doesn't load them, and battles load their own copy.
static IMAGES: AtomicPtr<u8> = AtomicPtr::new(null_mut());

unsafe fn images() -> *mut u8 {
    let mut images = IMAGES.load(Ordering::Relaxed);
    if images.is_null() {
        images = game::load_resource(c"simgui.bmx");
        IMAGES.store(images, Ordering::Relaxed);
    }
    images
}

/// Game function OpenHercUpgradeScreen, with our buttons added once it is open.
pub extern "C" fn open_with_buttons(screen: HercUpgradeScreen, input: *mut c_void, chassis: u32) {
    unsafe {
        if !screen.input().is_null() {
            // Already open, so the original does nothing.
            return original::open_herc_upgrade_screen(screen, input, chassis);
        }
        // The game reads the position of each control from its layout file,
        // which only has the game's own.
        screen.set_controls(GAME_CONTROLS as *mut *mut u8, GAME_CONTROL_COUNT);
        original::open_herc_upgrade_screen(screen, input, chassis);
        if settings::HERC_UPGRADE_BUTTONS.get() && !screen.input().is_null() {
            add(screen);
        }
    }
}

/// Puts the screen's controls and our buttons in our table, and has the screen
/// use it.
unsafe fn add(screen: HercUpgradeScreen) {
    let images = images();
    if images.is_null() {
        return;
    }
    let table = addr_of_mut!(TABLE).cast::<*mut u8>();
    let own = GAME_CONTROLS as *const *mut u8;
    table.copy_from_nonoverlapping(own, GAME_CONTROL_COUNT);

    let mut x = COLUMN_RIGHT + GAP_AFTER_COLUMN;
    for (number, button) in BUTTONS.iter().enumerate() {
        let control = control(number);
        game::init_pixel_button(control, button.image);
        control.add(0x1C).cast::<*const Methods>().write(&METHODS);

        let (width, height) = game::image_size(images, button.image);
        let place = control.cast::<i32>();
        place.write(x);
        place
            .add(1)
            .write(DONE_TOP + (DONE_AND_CANCEL_HEIGHT - height) / 2);
        place.add(2).write(width);
        place.add(3).write(height);
        x += width + GAP_BETWEEN;

        table.add(GAME_CONTROL_COUNT + number).write(control);
    }
    screen.set_controls(table, CONTROL_COUNT);
}

/// The memory of one of our buttons.
unsafe fn control(number: usize) -> *mut u8 {
    addr_of_mut!(CONTROLS)
        .cast::<PixelButton>()
        .add(number)
        .cast()
}

/// Whether the screen is open and uses our table.
unsafe fn has_buttons(screen: HercUpgradeScreen) -> bool {
    !screen.input().is_null() && screen.controls() == addr_of_mut!(TABLE).cast::<*mut u8>()
}

/// Shows the buttons on the main view of the screen, with at least two Hercs to
/// switch between, and hides them otherwise. Done once a frame.
///
/// On the main view the game draws the Herc's picture every frame, over this
/// part of the screen too, and then draws Repair, Sell, Done and Cancel again.
/// So the buttons are drawn again every frame as well.
pub unsafe fn show_or_hide(screen: HercUpgradeScreen) {
    if !has_buttons(screen) {
        return;
    }
    let show = screen.shows_herc() && game::herc_count() >= 2;
    let mut hidden_now = false;
    for number in 0..BUTTONS.len() {
        let control = control(number);
        if show {
            game::show_control(control);
        } else {
            hidden_now |= game::hide_control(control);
        }
    }
    // Hiding puts the background back where the buttons were. The game's own
    // controls there, like Yes and No when selling a Herc, were drawn before
    // that, so the game has to draw them again.
    if hidden_now {
        screen.invalidate_controls();
    }
}

/// How far to step through the fleet for the result of the screen's input, if
/// it comes from one of our buttons.
pub unsafe fn step_of(screen: HercUpgradeScreen, result: u32) -> Option<i32> {
    if !has_buttons(screen) {
        return None;
    }
    // The game's buttons give their place in the table, from 1.
    let number = (result as usize).checked_sub(GAME_CONTROL_COUNT + 1)?;
    BUTTONS.get(number).map(|button| button.step)
}

/// The line of help at the bottom of the screen, and the help after a click
/// with the right mouse button, while the mouse is on one of our buttons. The
/// game would look them up by the button's place in the table, and it has none
/// for ours.
pub unsafe fn show_help(screen: HercUpgradeScreen) {
    if !has_buttons(screen) {
        return;
    }
    let Some(number) = (screen.control_under_mouse() as usize).checked_sub(GAME_CONTROL_COUNT)
    else {
        return;
    };
    let Some(button) = BUTTONS.get(number) else {
        return;
    };
    game::show_status(button.status);
    if game::take_right_click() {
        game::show_message(button.help);
    }
}

/// Draws the button with the images of `simgui.bmx`, and without a label. The
/// game would take the label from the screen's texts by the button's place in
/// the table, and those after its own controls belong to other screens.
extern "C" fn draw(control: *mut u8, number: u32) {
    unsafe {
        let images = game::gui_images();
        let first_label = game::first_label();
        game::set_gui_images(IMAGES.load(Ordering::Relaxed));
        // Text 0 is no text.
        game::set_first_label(-(number as i32));

        let original: extern "C" fn(*mut u8, u32) = transmute(0x0045_38F0_usize);
        original(control, number);

        game::set_gui_images(images);
        game::set_first_label(first_label);
    }
}

/// Whether the mouse is on a pixel of the button's image in `simgui.bmx`.
extern "C" fn hit_test(control: *mut u8, mouse: *const c_void) -> u32 {
    unsafe {
        let images = game::gui_images();
        game::set_gui_images(IMAGES.load(Ordering::Relaxed));

        let original: extern "C" fn(*mut u8, *const c_void) -> u32 = transmute(0x0045_3840_usize);
        let hit = original(control, mouse);

        game::set_gui_images(images);
        hit
    }
}
