//! The game's own data and functions that we use.

use std::mem::transmute;

/// The game's data isn't always aligned.
unsafe fn read<T: Copy>(data: *const u8, offset: usize) -> T {
    data.add(offset).cast::<T>().read_unaligned()
}

/// A value at a fixed address in the game's memory.
unsafe fn global<T: Copy>(address: usize) -> T {
    (address as *const T).read_volatile()
}

/// The game's data about the battle.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Combat(*mut u8);

impl Combat {
    /// Asks the game to draw the minimap again. The game does the same after
    /// switching to one of its own views.
    pub unsafe fn redraw_minimap(self) {
        const MINIMAP: u8 = 0x02;
        let flags = self.0.add(0x2C);
        flags.write(flags.read() | MINIMAP);
    }
}

/// The minimap in the corner of the battle screen (MinimapView). It starts with
/// the area of hexes that it shows.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Minimap(*mut u8);

impl Minimap {
    pub fn area(self) -> Area {
        Area(self.0)
    }

    /// Which view: Show Elevation is 0, Show Ore Locations is 4.
    pub unsafe fn view(self) -> i32 {
        read(self.0, 0x28)
    }

    /// Pixels per hex, 2 to 8.
    pub unsafe fn scale(self) -> i32 {
        read(self.0, 0x34)
    }

    /// Where the centre of the map is drawn on the screen.
    pub unsafe fn center(self) -> (i32, i32) {
        (read(self.0, 0x48), read(self.0, 0x4C))
    }

    /// Which way the map is turned, 0 to 5.
    pub unsafe fn facing(self) -> i32 {
        read(self.0, 0x50)
    }
}

/// An area of hexes, and the hex the game is at while it goes through them
/// (HexArea).
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Area(*mut u8);

impl Area {
    pub unsafe fn grid(self) -> Grid {
        Grid(read(self.0, 0x00))
    }

    /// The column and row of the current hex.
    pub unsafe fn column_and_row(self) -> (i32, i32) {
        (read(self.0, 0x04), read(self.0, 0x08))
    }

    /// The number of the current hex, or `None` if it is off the map.
    pub unsafe fn hex(self) -> Option<usize> {
        let hex: i32 = read(self.0, 0x0C);
        (hex > 0).then_some(hex as usize)
    }
}

/// The hexes of the battle map (HexGrid).
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Grid(*mut u8);

impl Grid {
    pub unsafe fn center_column_and_row(self) -> (i32, i32) {
        (read(self.0, 0x10), read(self.0, 0x14))
    }

    pub unsafe fn center_hex(self) -> i32 {
        read(self.0, 0x18)
    }

    pub unsafe fn hex(self, number: usize) -> Hex {
        const SIZE: usize = 12;
        let first: *const u8 = read(self.0, 0x44);
        Hex(first.add(number * SIZE))
    }
}

/// One hex of the map (HexCell).
#[derive(Clone, Copy)]
pub struct Hex(*const u8);

impl Hex {
    pub unsafe fn terrain(self) -> u8 {
        read(self.0, 0x00)
    }

    /// What is on the hex, like trees or rocks. 0 for nothing.
    pub unsafe fn feature(self) -> u8 {
        read(self.0, 0x03)
    }
}

/// The planet's cost of moving onto each kind of terrain. 15 kinds, 0x27 bytes apart.
pub unsafe fn terrain_cost(terrain: u8) -> i32 {
    global::<u8>(0x004C_6923 + terrain as usize * 0x27).into()
}

/// The planet's number for how hard each feature is to cross, 8 bytes apart.
pub unsafe fn feature_term(feature: u8) -> i32 {
    global::<u8>(0x004C_6B6B + feature as usize * 8).into()
}

/// The planet's cost of the one feature that has a cost of its own.
pub unsafe fn special_feature_cost() -> i32 {
    global::<u8>(0x004C_68C3).into()
}

/// The 8 colours of Show Elevation. The first is the highest ground.
pub unsafe fn elevation_colour(number: usize) -> i32 {
    global::<u8>(0x0049_04A4 + number).into()
}

/// The colour of hexes that the player hasn't seen yet.
pub unsafe fn unexplored_colour() -> i32 {
    global(0x004B_C4BC)
}

/// The minimap that the game is drawing, set by `RenderAllMinimapHexes`.
pub unsafe fn minimap_being_drawn() -> Minimap {
    global(0x004C_6298)
}

/// Pixels per hex of the minimap that the game is drawing.
pub unsafe fn scale_being_drawn() -> i32 {
    global(0x004C_62A0)
}

/// Whether the player has seen the hex. Without fog of war, they have seen all.
pub unsafe fn is_explored(hex: usize) -> bool {
    let fog: *const u8 = global(0x004C_629C);
    if fog.is_null() {
        return true;
    }
    let explored: *const u8 = read(fog, 0x0C);
    explored.add(hex).read() != 0
}

/// At 2 pixels per hex, the game keeps each hex's place on the minimap.
pub unsafe fn kept_position(hex: usize) -> (i32, i32) {
    let positions: *const u8 = global(0x004D_35E8);
    let position = positions.add(hex * 8 + 4);
    (position.read().into(), position.add(1).read().into())
}

/// The menu command that the game is handling, or 0.
pub unsafe fn command() -> u32 {
    global(0x004B_B77C)
}

/// The minimap of the battle screen, and the settings that it uses.
const MINIMAP: usize = 0x004D_3698;
const MINIMAP_SETTINGS: usize = 0x004D_36F0;

/// Switches the minimap to another view, the way the game does it.
pub unsafe fn show_minimap_view(view: i32) {
    // Game function SetMinimapRect.
    let set: extern "C" fn(usize, usize) = transmute(0x0042_E2D0_usize);
    (MINIMAP_SETTINGS as *mut i32).write_volatile(view);
    set(MINIMAP, MINIMAP_SETTINGS);
}

/// Game functions SetHexAreaCenter and ForEachHexInArea: calls `visit` for each
/// hex of the area. `visit` returns 0, like the game's own callbacks.
pub unsafe fn for_each_hex(area: Area, visit: extern "C" fn(Area) -> i32) {
    let center: extern "C" fn(Area, i32) = transmute(0x0042_CB50_usize);
    let for_each: extern "C" fn(Area, extern "C" fn(Area) -> i32) = transmute(0x0042_CF20_usize);
    center(area, area.grid().center_hex());
    for_each(area, visit);
}

/// Game function RotateHexOffset: turns a column and row by `facing` steps.
pub unsafe fn rotate(offset: &mut [i32; 2], facing: i32) {
    let function: extern "C" fn(*mut [i32; 2], i32) = transmute(0x0042_B3D0_usize);
    function(offset, facing);
}

/// The picture of the screen, which the game draws into.
const SCREEN: usize = 0x0051_3888;

/// Game functions SetDrawColors and DrawRectangle: fills a square.
pub unsafe fn fill_square(x: i32, y: i32, size: i32, colour: i32) {
    let set_colours: extern "C" fn(usize, i32, i32) = transmute(0x0047_B930_usize);
    let rectangle: extern "C" fn(usize, i32, i32, i32, i32) = transmute(0x0047_BAD0_usize);
    set_colours(SCREEN, colour, colour);
    rectangle(SCREEN, x, y, size, size);
}

/// Game function PlotPixel2x2: draws a square of 2 x 2 pixels.
pub unsafe fn plot_2x2(x: i32, y: i32, colour: i32) {
    let function: extern "C" fn(i32, i32, i32, i32) = transmute(0x0047_F84E_usize);
    function(x, y, 2, colour);
}
