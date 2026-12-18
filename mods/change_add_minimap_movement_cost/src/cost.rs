//! What it costs to move onto a hex, and which colour that gets.

use crate::game::{self, Area, Hex, Minimap};
use std::sync::Mutex;

/// The different costs on the minimap, from cheapest to most costly.
static COSTS: Mutex<Vec<i32>> = Mutex::new(Vec::new());

/// Makes the list of costs. Done once each time the whole minimap is drawn,
/// for every hex, seen or not, so the colours don't change while exploring.
pub unsafe fn prepare(minimap: Minimap) {
    COSTS.lock().unwrap().clear();
    game::for_each_hex(minimap.area(), add_to_list);
}

extern "C" fn add_to_list(area: Area) -> i32 {
    unsafe {
        if let Some(number) = area.hex() {
            let cost = of(area.grid().hex(number));
            let mut costs = COSTS.lock().unwrap();
            if let Err(place) = costs.binary_search(&cost) {
                costs.insert(place, cost);
            }
        }
    }
    0
}

/// The cheapest cost gets the colour of the lowest ground, and the most costly
/// the colour of the highest. The others are spread out in between.
pub unsafe fn colour(hex: Hex) -> i32 {
    const HIGHEST: usize = 7;
    let costs = COSTS.lock().unwrap();
    let last = costs.len().saturating_sub(1);
    let place = match costs.binary_search(&of(hex)) {
        Ok(place) | Err(place) => place.min(last),
    };
    // Rounded to the nearest level. With one cost only, everything is level 0.
    let level = (place * HIGHEST + last / 2).checked_div(last).unwrap_or(0);
    game::elevation_colour(HIGHEST - level)
}

/// The cost of moving onto the hex, the way the game works it out in
/// `BuildTerrainMoveCostTable` and `GetTerrainMoveCost`. Left out: the climb or
/// descent from the hex next to it, and the herc's own speed, which would
/// change all costs in the same way.
pub unsafe fn of(hex: Hex) -> i32 {
    const KINDS_OF_TERRAIN: u8 = 15;
    const SPECIAL_FEATURE: u8 = 65;

    let mut cost = 0;
    let terrain = hex.terrain();
    if terrain < KINDS_OF_TERRAIN {
        cost = game::terrain_cost(terrain);
        // Rough terrain costs 3 times extra for each point above 16.
        let extra = (cost - 16) * 60 / 20;
        if extra > 0 {
            cost += extra;
        }
    }
    let feature = hex.feature();
    if (1..SPECIAL_FEATURE).contains(&feature) {
        cost += game::feature_term(feature) * 4 + 16;
    } else if feature == SPECIAL_FEATURE {
        cost += game::special_feature_cost();
    }
    cost.max(1)
}
