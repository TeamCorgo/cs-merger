//! Skip Cutscenes: the promotion videos no longer play by themselves, neither at the
//! start of a new campaign nor after a promotion. Only the last one, for Victor,
//! still plays. Players can watch all of them in Communications, under Previous
//! Promotions.

use injector_api::hooks;

/// The last rank.
const VICTOR: u8 = 14;

// original => replacement
hooks! {
    // Game function ConsumePromotionPending: every screen that can start a promotion
    // video asks this first. 1 means play it, 0 means go on to the base.
    0x0044_1399: extern "C" fn promotion_pending(company: *mut u8) -> i32
        => promotion_pending_only_for_victor;
}

extern "C" fn promotion_pending_only_for_victor(company: *mut u8) -> i32 {
    unsafe {
        let pending = company.add(0x446).cast::<i32>();
        let rank = company.add(0x43E).read();
        if pending.read_unaligned() == 0 {
            return 0;
        }
        // Like the original, whether or not the video plays.
        pending.write_unaligned(0);
        if rank == VICTOR {
            return 1;
        }
        // The screens set this when they start the video. The Herc Bay then says
        // "New technology available" once, if the new rank brings any.
        JUST_PROMOTED.write(1);
        0
    }
}

const JUST_PROMOTED: *mut u8 = 0x004D_044F as _;
