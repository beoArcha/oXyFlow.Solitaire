//! Playback speed bounds and stepping for the player window (not saved; game music stays at 100 %).

/// Lowest piece playback speed in percent.
pub const MIN_PIECE_SPEED: u8 = 50;
/// Highest piece playback speed in percent.
pub const MAX_PIECE_SPEED: u8 = 150;
/// Normal piece playback speed in percent.
pub const DEFAULT_PIECE_SPEED: u8 = 100;
/// Percentage step between adjacent speed slider positions.
pub const PIECE_SPEED_STEP: u8 = 5;

/// Clamps `percent` to [`MIN_PIECE_SPEED`]..=[`MAX_PIECE_SPEED`].
pub const fn clamp_piece_speed(percent: u8) -> u8 {
    if percent < MIN_PIECE_SPEED {
        MIN_PIECE_SPEED
    } else if percent > MAX_PIECE_SPEED {
        MAX_PIECE_SPEED
    } else {
        percent
    }
}

/// Steps `current` by [`PIECE_SPEED_STEP`] percent, clamped to the valid range.
pub const fn step_piece_speed(current: u8, forward: bool) -> u8 {
    let clamped = clamp_piece_speed(current);
    if forward {
        clamp_piece_speed(clamped.saturating_add(PIECE_SPEED_STEP))
    } else {
        clamp_piece_speed(clamped.saturating_sub(PIECE_SPEED_STEP))
    }
}
