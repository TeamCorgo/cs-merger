//! Fills the gaps in the battle screen's frame.
//!
//! The game's art for the bottom bar and the left column has a fixed length,
//! and stays black after that in pictures that are wider or taller. The numbers
//! were measured in the game's picture.

use crate::render::Rect;

/// Index 0 of the palette: nothing was drawn here.
const EMPTY: u8 = 0;

/// The bar is on the last rows, and ends at this column.
const BAR_ROWS: i32 = 86;
const BAR_END: i32 = 1606;
/// The pattern at its end repeats after this many columns.
const BAR_PERIOD: i32 = 431;

/// The left column ends at this row, with an end piece that starts at `TOP`.
const COLUMN_WIDTH: i32 = 148;
const COLUMN_END: i32 = 1023;
const COLUMN_TOP: i32 = 1012;
/// Above this row, these columns still belong to the pattern before the piece.
const COLUMN_FULL: i32 = 1016;
const COLUMN_PATTERN: std::ops::Range<i32> = 20..130;
/// Recognises the end piece, so we leave anything else alone.
const COLUMN_PIECE_HASH: u32 = 0x0824_BEEB;

/// The game's picture.
pub struct Source<'a> {
    pub pixels: &'a [u8],
    /// Bytes from one line to the next.
    pub stride: usize,
    /// The last line of the picture comes first in memory.
    pub bottom_up: bool,
    /// Lines in memory, which can be more than `height`.
    pub lines: usize,
    pub width: i32,
    pub height: i32,
}

impl Source<'_> {
    /// A row as the game drew it.
    fn row(&self, y: i32) -> &[u8] {
        let y = y as usize;
        let line = if self.bottom_up {
            self.lines - 1 - y
        } else {
            y
        };
        &self.pixels[line * self.stride..][..self.width as usize]
    }

    /// Writes a row with the gaps filled to `out`. `move_piece` is the result
    /// of `has_column_piece`.
    pub fn filled_row(&self, y: i32, move_piece: bool, out: &mut Vec<u8>) {
        out.clear();
        out.extend_from_slice(self.row(y));
        if self.width > BAR_END && y >= self.height - BAR_ROWS {
            for x in BAR_END as usize..out.len() {
                if out[x] == EMPTY {
                    let (end, period) = (BAR_END as usize, BAR_PERIOD as usize);
                    out[x] = out[end - period + (x - end) % period];
                }
            }
        }
        if move_piece && y >= COLUMN_TOP {
            self.fill_column(y, out);
        }
    }

    /// Moves the column's end piece to the bottom of the picture, with plain
    /// colours between.
    fn fill_column(&self, y: i32, out: &mut [u8]) {
        let from = y - (self.height - COLUMN_END);
        for x in 0..COLUMN_WIDTH {
            let pixel = &mut out[x as usize];
            let replace = if y < COLUMN_END {
                in_column_piece(x, y)
            } else {
                *pixel == EMPTY
            };
            if replace {
                *pixel = if in_column_piece(x, from) {
                    self.row(from)[x as usize]
                } else {
                    plain_column_colour(x)
                };
            }
        }
    }

    /// Whether the left column's end piece is there and has to be moved down.
    pub fn has_column_piece(&self) -> bool {
        if self.height <= COLUMN_END || self.width < COLUMN_WIDTH {
            return false;
        }
        // FNV-1a.
        let hash = (COLUMN_TOP..COLUMN_END)
            .flat_map(|y| &self.row(y)[..COLUMN_WIDTH as usize])
            .fold(0x811C_9DC5_u32, |hash, &pixel| {
                (hash ^ u32::from(pixel)).wrapping_mul(0x0100_0193)
            });
        hash == COLUMN_PIECE_HASH
    }

    /// When `part` of the picture changed, the parts filled from it that have
    /// to be drawn again too.
    pub fn also_changed(&self, part: Rect) -> [Option<Rect>; 2] {
        let Some(part) = part.clip(self.width, self.height) else {
            return [None, None];
        };
        [self.bar_changed(part), self.column_changed(part)]
    }

    fn bar_changed(&self, part: Rect) -> Option<Rect> {
        let top = part.y.max(self.height - BAR_ROWS);
        let bottom = part.y + part.h;
        let touches_pattern = part.x < BAR_END && part.x + part.w > BAR_END - BAR_PERIOD;
        (self.width > BAR_END && bottom > top && touches_pattern).then(|| Rect {
            x: BAR_END,
            y: top,
            w: self.width - BAR_END,
            h: bottom - top,
        })
    }

    fn column_changed(&self, part: Rect) -> Option<Rect> {
        let has_column = self.height > COLUMN_END && self.width >= COLUMN_WIDTH;
        let touches = part.x < COLUMN_WIDTH && part.y + part.h > COLUMN_TOP;
        (has_column && touches).then(|| Rect {
            x: 0,
            y: COLUMN_TOP,
            w: COLUMN_WIDTH,
            h: self.height - COLUMN_TOP,
        })
    }
}

fn in_column_piece(x: i32, y: i32) -> bool {
    (COLUMN_TOP..COLUMN_END).contains(&y) && (y >= COLUMN_FULL || !COLUMN_PATTERN.contains(&x))
}

/// The palette index of the column where it has no pattern.
fn plain_column_colour(x: i32) -> u8 {
    match x {
        141..=145 => 63,
        147 => 67,
        _ => 65,
    }
}
