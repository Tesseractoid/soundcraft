//! Compatibility facade for SoundCraft's shared session document crate.
//!
//! Engine and UI adapters depend on this name, while the wire schema, JSON reader/writer,
//! validation, and bundle format live in `craft-scraft-format`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

mod instrument;
mod live;
mod midi_input;
mod palette;

pub use craft_scraft_format::*;
pub use instrument::{INSTRUMENT_AUTO_SLOT, TrackPlugins, auto_param_label, parse_auto_param};
pub use live::{LivePlugins, LiveSlot};
pub use midi_input::MidiInput;
pub use palette::{PALETTE_COLUMNS, PALETTE_LEN, PALETTE_ROWS, palette_color, palette_index_color};

/// Replace a pencil stroke, preserving the curve outside its inclusive span.
/// Each new segment overwrites earlier samples on a retraced part of the stroke.
pub fn draw_automation_stroke(lane: &mut AutomationLane, points: &[(i64, f32)], default: f32) {
    let Some(&(first, value)) = points.first() else { return };
    let mut drawn = std::collections::BTreeMap::from([(first, value)]);
    let mut prev = first;
    for &(at, value) in &points[1..] {
        let (lo, hi) = (prev.min(at), prev.max(at));
        let overwritten: Vec<_> = drawn.range(lo..=hi).map(|(&key, _)| key).filter(|&key| key != prev).collect();
        for key in overwritten {
            drawn.remove(&key);
        }
        drawn.insert(at, value);
        prev = at;
    }
    let (Some((&start, _)), Some((&end, _))) = (drawn.first_key_value(), drawn.last_key_value()) else { return };
    if points.len() == 1 {
        lane.set_point(start, value);
        return;
    }
    let before = lane.value_at(start.saturating_sub(1), default);
    let after = lane.value_at(end.saturating_add(1), default);
    lane.points.retain(|p| p.at < start || p.at > end);
    if start > 0 {
        lane.set_point(start - 1, before);
    }
    if end < i64::MAX {
        lane.set_point(end + 1, after);
    }
    for (at, value) in drawn {
        lane.set_point(at, value);
    }
}
