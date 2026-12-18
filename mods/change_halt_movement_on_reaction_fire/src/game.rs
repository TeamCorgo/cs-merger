//! The game's own data that we use.

/// The game's data about the battle.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Combat(*mut u8);

/// The game's data about a unit in the battle.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Unit(*mut u8);

/// The game's data isn't always aligned.
unsafe fn read<T: Copy>(data: *mut u8, offset: usize) -> T {
    data.add(offset).cast::<T>().read_unaligned()
}

impl Combat {
    /// The player who looks at this screen. During the computer's turn, this is still
    /// the human player.
    pub unsafe fn viewing_player(self) -> i32 {
        read(self.0, 0x986)
    }
}

impl Unit {
    pub unsafe fn owner(self) -> i32 {
        read(self.0, 0x08)
    }

    /// Whether the path that the unit walks goes on after the hex it is on.
    pub unsafe fn has_hexes_to_go(self) -> bool {
        let path: *mut u8 = read(self.0, 0x52);
        if path.is_null() {
            return false;
        }
        // The path starts with its hexes, and the last one is followed by a 0.
        let next: i32 = read(path, 0x488);
        let hex: i32 = read(path, next as usize * 4);
        hex != 0
    }

    /// Asks the unit to stop on the hex it is on. The game does the same when the unit
    /// spots an enemy.
    pub unsafe fn halt(self) {
        const STOP: u8 = 3;
        self.0.add(0x56).write(STOP);
    }
}
