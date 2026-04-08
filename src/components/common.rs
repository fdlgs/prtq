
//! Stuff common to all modules


pub const TOT_CHIPS: usize = 23;

/// ANIM_DUR is the "dur"  duration parameter common to all svg animation.
pub const ANIM_DUR: f32 = 0.5 * 2.;
pub const BOARD_X_MARGIN: i32 = 400 - 28_000;
pub const BOARD_Y_MARGIN: i32 = 1800 + 1_000;

pub const CELL_SIZE: usize = 8;
// pub const CELL_MAX: usize = CELL_SIZE - 1;
pub const J_SIZE: usize = 5;
pub const J_MAX: usize = J_SIZE-1;
pub const I_SIZE: usize = J_SIZE;
// pub const I_MAX: usize = I_SIZE-1;

pub const CELLBASE_Y_SPACING: i32 = 10_392;
pub const CELLBASE_X_SPACING: i32 = 24_000;
pub const CELLBASE_X_HALF_SPACING: i32 = CELLBASE_X_SPACING / 2;
pub const CHIP_HEIGHT: i32 = 7425;
pub const CHIP_Y_SPACING: i32 = 1_925;
const CHIP_Y_GAP: i32 = 500;
pub const CHIP_Y_CLEARANCE: i32 = CHIP_HEIGHT - CHIP_Y_SPACING + CHIP_Y_GAP;
// pub const CHIP_Z_HALF_SPACING: i32 = 1_925 / 2;

