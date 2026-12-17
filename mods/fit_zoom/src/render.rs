//! Enlarges the game's picture.

use crate::art::Source;
use crate::settings::Look;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    /// The part inside a picture of this size, if any.
    pub fn clip(self, width: i32, height: i32) -> Option<Rect> {
        let (x, y) = (self.x.max(0), self.y.max(0));
        let right = self.x.saturating_add(self.w).min(width);
        let bottom = self.y.saturating_add(self.h).min(height);
        (self.w > 0 && self.h > 0 && right > x && bottom > y).then(|| Rect {
            x,
            y,
            w: right - x,
            h: bottom - y,
        })
    }
}

/// The enlarged picture. Colours are 0x00RRGGBB, line by line from the top.
pub struct Target<'a> {
    pub pixels: &'a mut [u32],
    pub width: i32,
    pub height: i32,
}

/// Draws the changed `part` of the source, and returns which part of the target
/// that is.
pub fn render(
    source: &Source,
    palette: &[u32; 256],
    target: &mut Target,
    part: Rect,
    look: Look,
) -> Option<Rect> {
    // Blending is for enlarging only, and counts columns in 16 bits.
    let shrinks = target.width < source.width || target.height < source.height;
    if look == Look::Sharp || shrinks || source.width > 0xFFFF {
        sharp(source, palette, target, part)
    } else {
        smooth(source, palette, target, part)
    }
}

/// Each pixel gets the colour of the source pixel it lies in.
fn sharp(source: &Source, palette: &[u32; 256], target: &mut Target, part: Rect) -> Option<Rect> {
    let area = target_area(source, target, part)?;
    let move_piece = source.has_column_piece();
    let columns: Vec<usize> = (area.x..area.x + area.w)
        .map(|x| source_pixel(x, source.width, target.width) as usize)
        .collect();
    let mut row = Vec::new();
    let mut previous = None;

    for y in area.y..area.y + area.h {
        let from = source_pixel(y, source.height, target.height);
        let start = y as usize * target.width as usize + area.x as usize;
        if previous == Some(from) {
            let above = start - target.width as usize;
            target
                .pixels
                .copy_within(above..above + columns.len(), start);
            continue;
        }
        previous = Some(from);
        source.filled_row(from, move_piece, &mut row);
        for (pixel, &x) in target.pixels[start..].iter_mut().zip(&columns) {
            *pixel = palette[usize::from(row[x])];
        }
    }
    Some(area)
}

/// Each pixel is a blend of the four source pixels around it (bilinear).
fn smooth(source: &Source, palette: &[u32; 256], target: &mut Target, part: Rect) -> Option<Rect> {
    // The neighbours of a changed pixel blend with it, so they change too.
    let part = part.clip(source.width, source.height)?;
    let part = Rect {
        x: part.x - 1,
        y: part.y - 1,
        w: part.w + 2,
        h: part.h + 2,
    };
    let area = target_area(source, target, part)?;
    let move_piece = source.has_column_piece();
    let columns: Vec<Blend> = (area.x..area.x + area.w)
        .map(|x| Blend::at(x, source.width, target.width))
        .collect();
    let mut row = Vec::new();
    let mut load = |y: i32, line: &mut Line| {
        if line.y != Some(y) {
            source.filled_row(y, move_piece, &mut row);
            line.blend(y, &row, palette, &columns);
        }
    };
    // Source rows, already blended from left to right.
    let (mut upper, mut lower) = (Line::default(), Line::default());

    for y in area.y..area.y + area.h {
        let rows = Blend::at(y, source.height, target.height);
        if lower.y == Some(rows.first as i32) {
            std::mem::swap(&mut upper, &mut lower);
        }
        load(rows.first as i32, &mut upper);
        load(rows.second as i32, &mut lower);

        let start = y as usize * target.width as usize + area.x as usize;
        let lines = upper.colours.iter().zip(&lower.colours);
        for (pixel, (a, b)) in target.pixels[start..].iter_mut().zip(lines) {
            let mix = |i: usize| {
                let sum = u64::from(a[i]) * u64::from(0x1_0000 - rows.weight)
                    + u64::from(b[i]) * u64::from(rows.weight);
                ((sum + (1 << 23)) >> 24) as u32
            };
            *pixel = mix(0) << 16 | mix(1) << 8 | mix(2);
        }
    }
    Some(area)
}

/// Two neighbouring source pixels, and how much the second one counts, from 0
/// to 0xFFFF.
struct Blend {
    first: usize,
    second: usize,
    weight: u32,
}

impl Blend {
    /// For the centre of a target pixel.
    fn at(position: i32, source: i32, target: i32) -> Blend {
        let (p, s, t) = (i64::from(position), i64::from(source), i64::from(target));
        let last = s - 1;
        let centre = (((2 * p + 1) * s) << 16) / (2 * t) - 0x8000;
        let centre = centre.clamp(0, last << 16);
        let first = centre >> 16;
        Blend {
            first: first as usize,
            second: (first + 1).min(last) as usize,
            weight: (centre & 0xFFFF) as u32,
        }
    }
}

/// A source row, blended from left to right. Red, green and blue from 0 to 0xFF00.
#[derive(Default)]
struct Line {
    y: Option<i32>,
    colours: Vec<[u16; 3]>,
}

impl Line {
    fn blend(&mut self, y: i32, row: &[u8], palette: &[u32; 256], columns: &[Blend]) {
        self.y = Some(y);
        self.colours.clear();
        self.colours.extend(columns.iter().map(|c| {
            let a = palette[usize::from(row[c.first])];
            let b = palette[usize::from(row[c.second])];
            [16, 8, 0].map(|shift| {
                let (a, b) = (a >> shift & 0xFF, b >> shift & 0xFF);
                ((a * (0x1_0000 - c.weight) + b * c.weight) >> 8) as u16
            })
        }));
    }
}

/// The source pixel that a target pixel lies in.
fn source_pixel(position: i32, source: i32, target: i32) -> i32 {
    (i64::from(position) * i64::from(source) / i64::from(target)) as i32
}

/// The target pixels that lie in this part of the source.
fn target_area(source: &Source, target: &Target, part: Rect) -> Option<Rect> {
    let part = part.clip(source.width, source.height)?;
    let first = |position: i32, source: i32, target: i32| {
        let (p, s, t) = (i64::from(position), i64::from(source), i64::from(target));
        ((p * t + s - 1) / s) as i32
    };
    let x = first(part.x, source.width, target.width);
    let y = first(part.y, source.height, target.height);
    let right = first(part.x + part.w, source.width, target.width);
    let bottom = first(part.y + part.h, source.height, target.height);
    Rect {
        x,
        y,
        w: right - x,
        h: bottom - y,
    }
    .clip(target.width, target.height)
}
