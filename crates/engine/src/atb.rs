//! ATB gauge timing.

use crate::status::StatusKind;

/// Duration of one battle tick, in milliseconds.
pub const TICK_MS: u32 = 100;

/// A full ATB gauge, in basis points.
pub const ATB_FULL: u32 = 10_000;

/// Gauge gained per tick at Agility 50 with no status: 1.25%, a full gauge
/// every 8 s. Slow enough to think between turns.
const BASE_GAIN: u32 = 125;

/// Highest Agility that still speeds the gauge up: a full gauge every 4 s.
const MAX_AGILITY: u32 = 255;

/// Gauge gained in one tick: `BASE × (Agility + 155) / 205 × speed%`,
/// with Agility capped at 255. The line goes through 8 s at Agility 50
/// and 4 s at 255, so speed grows with Agility but never past twice the
/// base. `speed_percent` is what the statuses leave of it ([`speed_percent`]).
pub(crate) fn gain_per_tick(agility: u16, speed_percent: u32) -> u32 {
    let agility = u32::from(agility).min(MAX_AGILITY);
    BASE_GAIN * (agility + 155) / 205 * speed_percent / 100
}

/// The gauge speed the statuses a combatant `has` leave, in percent: Haste
/// doubles it, a night at the inn (Well Rested) raises it by half when no
/// Haste does more, Slow takes half of the normal speed away and Paralysis a
/// quarter (the two add up), Sleep, Stun and Freeze stop it.
pub(crate) fn speed_percent(has: impl Fn(StatusKind) -> bool) -> u32 {
    if has(StatusKind::Sleep) || has(StatusKind::Stun) || has(StatusKind::Freeze) {
        return 0;
    }
    let mut percent: u32 = if has(StatusKind::Haste) {
        200
    } else if has(StatusKind::WellRested) {
        150
    } else {
        100
    };
    if has(StatusKind::Slow) {
        percent -= 50;
    }
    if has(StatusKind::Paralyze) {
        percent -= 25;
    }
    percent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticks_to_fill(agility: u16, speed: u32) -> u32 {
        ATB_FULL.div_ceil(gain_per_tick(agility, speed))
    }

    #[test]
    fn agility_50_fills_the_gauge_in_8_seconds() {
        assert_eq!(ticks_to_fill(50, 100) * TICK_MS, 8000);
    }

    #[test]
    fn agility_255_fills_the_gauge_in_4_seconds() {
        assert_eq!(ticks_to_fill(255, 100) * TICK_MS, 4000);
    }

    #[test]
    fn agility_above_255_is_no_faster() {
        assert_eq!(gain_per_tick(999, 100), gain_per_tick(255, 100));
    }

    #[test]
    fn agility_100_fills_the_gauge_in_about_6_5_seconds() {
        assert_eq!(ticks_to_fill(100, 100), 65);
    }

    #[test]
    fn agility_1_fills_the_gauge_in_about_10_6_seconds() {
        assert_eq!(ticks_to_fill(1, 100), 106);
    }

    #[test]
    fn haste_doubles_and_slow_halves_the_speed() {
        assert_eq!(ticks_to_fill(50, 200), 40);
        assert_eq!(ticks_to_fill(50, 50), 162); // 62.5 per tick, truncated
    }

    #[test]
    fn a_rest_raises_the_speed_by_half_and_a_haste_wins_over_it() {
        let with = |held: &'static [StatusKind]| move |status| held.contains(&status);
        assert_eq!(speed_percent(with(&[StatusKind::WellRested])), 150);
        assert_eq!(
            speed_percent(with(&[StatusKind::WellRested, StatusKind::Haste])),
            200
        );
    }

    #[test]
    fn paralysis_slows_by_a_quarter_and_adds_up_with_slow() {
        let with = |held: &'static [StatusKind]| move |status| held.contains(&status);
        assert_eq!(speed_percent(with(&[StatusKind::Paralyze])), 75);
        assert_eq!(
            speed_percent(with(&[StatusKind::Slow, StatusKind::Paralyze])),
            25
        );
        assert_eq!(
            speed_percent(with(&[StatusKind::Sleep, StatusKind::Haste])),
            0
        );
    }

    #[test]
    fn a_stopped_gauge_does_not_move() {
        assert_eq!(gain_per_tick(255, 0), 0);
    }
}
