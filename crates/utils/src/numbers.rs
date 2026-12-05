//! Clamping, saturating and rounding number conversions.
//!
//! `as` casts silently wrap or truncate; these helpers make the intended
//! behavior (clamp or saturate) explicit and impossible to get wrong.

/// Clamps `value` into `min..=max`, then converts it to `u8`.
///
/// Use it for percentages or small counters computed with signed arithmetic
/// (where intermediate values may go negative or above the range).
///
/// # Examples
///
/// ```
/// use utils::numbers::clamp_to_u8;
///
/// // A chance computed as 95 + bonus − penalty, kept within 25..=100.
/// assert_eq!(clamp_to_u8(140, 25, 100), 100);
/// assert_eq!(clamp_to_u8(-30, 25, 100), 25);
/// assert_eq!(clamp_to_u8(80, 25, 100), 80);
/// ```
#[must_use]
pub fn clamp_to_u8(value: i32, min: u8, max: u8) -> u8 {
    let clamped = value.clamp(i32::from(min), i32::from(max));
    u8::try_from(clamped).unwrap_or(max)
}

/// Converts to `u16`, saturating at `u16::MAX` instead of wrapping.
///
/// Use it when a wide intermediate (`u64` arithmetic) must land in a `u16`
/// field and anything too large simply means "as much as possible".
///
/// # Examples
///
/// ```
/// use utils::numbers::saturating_u16;
///
/// assert_eq!(saturating_u16(42), 42);
/// assert_eq!(saturating_u16(1_000_000), u16::MAX);
/// ```
#[must_use]
pub fn saturating_u16(value: u64) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// Converts a `u64` to `u32`, saturating at `u32::MAX`.
///
/// For values computed in a wider type that must fit a `u32` field, where
/// anything too large means "as much as possible".
///
/// # Examples
///
/// ```
/// use utils::numbers::saturating_u32;
///
/// assert_eq!(saturating_u32(42), 42);
/// assert_eq!(saturating_u32(10_000_000_000), u32::MAX);
/// ```
#[must_use]
pub fn saturating_u32(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Rounds a non-negative `f64` to the nearest `u32`: below zero (or NaN)
/// gives 0, above `u32::MAX` gives `u32::MAX`.
///
/// For a formula that needs a fractional power or weight and ends in a
/// whole number (a max HP).
///
/// # Examples
///
/// ```
/// use utils::numbers::round_to_u32;
///
/// assert_eq!(round_to_u32(2.5), 3);
/// assert_eq!(round_to_u32(1_234.49), 1_234);
/// assert_eq!(round_to_u32(-3.0), 0);
/// assert_eq!(round_to_u32(f64::NAN), 0);
/// assert_eq!(round_to_u32(1e12), u32::MAX);
/// ```
#[must_use]
pub fn round_to_u32(value: f64) -> u32 {
    if value.is_nan() || value <= 0.0 {
        0
    } else if value >= f64::from(u32::MAX) {
        u32::MAX
    } else {
        // In range and non-negative after the checks above: the cast cannot
        // truncate or lose the sign.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let rounded = value.round() as u32;
        rounded
    }
}
