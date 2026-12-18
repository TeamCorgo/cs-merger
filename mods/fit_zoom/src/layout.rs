//! How big the picture is, and where it goes. Only arithmetic.

use crate::render::Rect;

const MIN_WIDTH: i64 = 640;
const MAX_WIDTH: i64 = 5120;
const MIN_HEIGHT: i64 = 480;
/// The game can't handle more.
const MAX_HEIGHT: i64 = 1200;

/// The size of the picture in battles: the shape of the window, with the
/// shorter side as in the original 640 x 480.
pub fn battle_size(window_width: i32, window_height: i32) -> (i32, i32) {
    if window_width < 1 || window_height < 1 {
        return (640, 480);
    }
    let (ww, wh) = (i64::from(window_width), i64::from(window_height));
    if ww * 480 >= wh * 640 {
        // To the nearest multiple of 4.
        let width = ((ww * 480 + wh / 2) / wh + 2) & !3;
        (width.clamp(MIN_WIDTH, MAX_WIDTH) as i32, 480)
    } else {
        let height = (wh * 640 + ww / 2) / ww;
        (640, height.clamp(MIN_HEIGHT, MAX_HEIGHT) as i32)
    }
}

/// Where a picture goes: as big as fits in the space, and centred. `None` if
/// there is no space, like in a minimised window.
pub fn place(space: (i32, i32), picture: (i32, i32)) -> Option<Rect> {
    if space.0 < 1 || space.1 < 1 || picture.0 < 1 || picture.1 < 1 {
        return None;
    }
    let (sw, sh) = (i64::from(space.0), i64::from(space.1));
    let (pw, ph) = (i64::from(picture.0), i64::from(picture.1));
    let (mut w, mut h) = if sw * ph <= sh * pw {
        (sw, ((sw * ph + pw / 2) / pw).max(1))
    } else {
        (((sh * pw + ph / 2) / ph).max(1), sh)
    };
    // Rather stretch it by up to 2% than leave a thin black border.
    if w * 50 >= sw * 49 {
        w = sw;
    }
    if h * 50 >= sh * 49 {
        h = sh;
    }
    Some(Rect {
        x: ((sw - w) / 2) as i32,
        y: ((sh - h) / 2) as i32,
        w: w as i32,
        h: h as i32,
    })
}

/// Where a picture goes at its own size: centred. Made smaller to fit if the
/// space is too small for it. `None` if there is no space.
pub fn centre(space: (i32, i32), picture: (i32, i32)) -> Option<Rect> {
    if picture.0 > space.0 || picture.1 > space.1 {
        return place(space, picture);
    }
    Some(Rect {
        x: (space.0 - picture.0) / 2,
        y: (space.1 - picture.1) / 2,
        w: picture.0,
        h: picture.1,
    })
}

/// Converts a position from a length of `from` to a length of `to`.
pub fn scale(position: i32, to: i32, from: i32) -> i32 {
    if from < 1 {
        return position;
    }
    (i64::from(position) * i64::from(to)).div_euclid(i64::from(from)) as i32
}
