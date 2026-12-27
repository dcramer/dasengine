//! Deterministic, zero-allocation-per-tick structured observing logbook for the 36 Field Guide targets.

/// Number of curated celestial targets in `guide::TARGETS`.
pub const TARGET_COUNT: usize = 36;

/// Epoch local time in Boulder, Colorado: `20:15` MDT in minutes since midnight.
pub const EPOCH_MINUTE_MDT: u16 = 20 * 60 + 15;
const MINUTES_PER_DAY: u16 = 24 * 60;

/// Observing instrument codes stored in [`LogEntry::scope_kind`].
pub const SCOPE_NAKED_EYE: u8 = 0;
pub const SCOPE_FINDER: u8 = 1;
pub const SCOPE_BIG_TUB_8: u8 = 2;
pub const SCOPE_LARKSPUR_80: u8 = 3;

/// Optical filter codes stored in [`LogEntry::filter`].
pub const FILTER_CLEAR: u8 = 0;
pub const FILTER_ND25: u8 = 1;
pub const FILTER_UHC: u8 = 2;

/// Structured observation record for a single celestial target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogEntry {
    pub logged: bool,
    /// Minutes elapsed past the `20:15` MDT observing epoch when observed.
    pub elapsed_min: u16,
    /// `0 = Naked Eye`, `1 = Finder 8x50`, `2 = Big Tub 8`, `3 = Larkspur 80`.
    pub scope_kind: u8,
    /// Eyepiece focal length in mm (`0 = none`, `32`, `9`).
    pub eyepiece_mm: u8,
    /// Whether the 2× Barlow lens was inserted in the optical train.
    pub barlow: bool,
    /// `0 = clear`, `1 = ND25`, `2 = UHC`.
    pub filter: u8,
    /// Rounded magnification (e.g. `38`, `133`, `267`, `19`, `67`, `133`).
    pub power: u16,
    /// Sky quality in tenths of mag/arcsec² (e.g. `211` for `SQM 21.1`).
    pub sqm_tenths: u8,
}

/// Fixed-capacity observing logbook tracking best optical detail and sky quality for all 36 targets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservingLog {
    entries: [LogEntry; TARGET_COUNT],
}

impl Default for ObservingLog {
    fn default() -> Self {
        Self::new()
    }
}

impl ObservingLog {
    /// Create an empty observing logbook with zero heap allocation.
    pub const fn new() -> Self {
        Self {
            entries: [LogEntry {
                logged: false,
                elapsed_min: 0,
                scope_kind: SCOPE_NAKED_EYE,
                eyepiece_mm: 0,
                barlow: false,
                filter: FILTER_CLEAR,
                power: 0,
                sqm_tenths: 0,
            }; TARGET_COUNT],
        }
    }

    /// Borrow the structured entry for target `index`, if within `0..TARGET_COUNT`.
    pub fn get(&self, index: usize) -> Option<&LogEntry> {
        self.entries.get(index)
    }

    /// Borrow all 36 fixed logbook slots.
    pub const fn entries(&self) -> &[LogEntry; TARGET_COUNT] {
        &self.entries
    }

    /// Whether target `index` has been logged.
    pub fn is_logged(&self, index: usize) -> bool {
        self.entries.get(index).is_some_and(|entry| entry.logged)
    }

    /// Reconstruct a 64-bit logged target bitmask matching `FieldTools::logged_mask`.
    pub fn logged_mask(&self) -> u64 {
        let mut mask = 0u64;
        for (idx, entry) in self.entries.iter().enumerate() {
            if entry.logged {
                mask |= 1u64 << idx;
            }
        }
        mask
    }

    /// Record a sighting for target `index`.
    ///
    /// Stores the first sighting and returns `true` when the target is newly logged.
    /// For an already-logged target, upgrades the stored record in place when observed at
    /// higher optical detail or cleaner sky conditions, returning `false`.
    pub fn record(&mut self, index: usize, mut entry: LogEntry) -> bool {
        let Some(slot) = self.entries.get_mut(index) else {
            return false;
        };
        entry.logged = true;
        if !slot.logged {
            *slot = entry;
            return true;
        }
        if observation_rank(&entry) > observation_rank(slot) {
            *slot = entry;
        }
        false
    }

    /// Format a concise, authentic astronomer's log line, e.g.
    /// `"20:28 · Big Tub 8 · 9mm+2× (267×) · UHC · SQM 21.1"`.
    pub fn format_entry(entry: &LogEntry) -> String {
        format_entry(entry)
    }

    /// Exact rounded magnification `(focal_mm * if barlow { 2.0 } else { 1.0 } / eyepiece_mm).round() as u16`.
    pub fn rounded_magnification(focal_mm: f32, eyepiece_mm: f32, barlow: bool) -> u16 {
        rounded_magnification(focal_mm, eyepiece_mm, barlow)
    }

    /// Return `(logged_count, total_targets)`.
    pub fn summary(&self) -> (usize, usize) {
        let logged = self.entries.iter().filter(|entry| entry.logged).count();
        (logged, TARGET_COUNT)
    }
}

/// Human-readable instrument name for [`LogEntry::scope_kind`].
pub const fn scope_label(scope_kind: u8) -> &'static str {
    match scope_kind {
        SCOPE_FINDER => "Finder 8x50",
        SCOPE_BIG_TUB_8 => "Big Tub 8",
        SCOPE_LARKSPUR_80 => "Larkspur 80",
        _ => "Naked Eye",
    }
}

/// Human-readable optical filter label for [`LogEntry::filter`], or `None` when clear.
pub const fn filter_label(filter: u8) -> Option<&'static str> {
    match filter {
        FILTER_ND25 => Some("ND25"),
        FILTER_UHC => Some("UHC"),
        _ => None,
    }
}

/// Convert a continuous SQM reading (mag/arcsec²) into tenths (e.g. `21.12 -> 211`).
pub fn sqm_to_tenths(sqm: f32) -> u8 {
    if !sqm.is_finite() || sqm <= 0.0 {
        return 0;
    }
    let tenths = (sqm * 10.0).round();
    if tenths >= f32::from(u8::MAX) { u8::MAX } else { tenths as u8 }
}

/// Exact rounded magnification `(focal_mm * if barlow { 2.0 } else { 1.0 } / eyepiece_mm).round() as u16`.
pub fn rounded_magnification(focal_mm: f32, eyepiece_mm: f32, barlow: bool) -> u16 {
    if !focal_mm.is_finite() || !eyepiece_mm.is_finite() || focal_mm <= 0.0 || eyepiece_mm <= 0.0 {
        return 0;
    }
    let factor = if barlow { 2.0 } else { 1.0 };
    let mag = (focal_mm * factor / eyepiece_mm).round();
    if !mag.is_finite() || mag <= 0.0 {
        0
    } else if mag >= f32::from(u16::MAX) {
        u16::MAX
    } else {
        mag as u16
    }
}

/// Format `elapsed_min` past the `20:15` MDT epoch as `HH:MM`, wrapping cleanly across midnight.
pub fn format_clock(elapsed_min: u16) -> String {
    let total = (u32::from(EPOCH_MINUTE_MDT) + u32::from(elapsed_min)) % u32::from(MINUTES_PER_DAY);
    let hour = total / 60;
    let minute = total % 60;
    format!("{hour:02}:{minute:02}")
}

/// Format a concise, authentic astronomer's log line, e.g.
/// `"20:28 · Big Tub 8 · 9mm+2× (267×) · UHC · SQM 21.1"`.
/// Returns an empty string when `entry.logged` is `false`.
pub fn format_entry(entry: &LogEntry) -> String {
    if !entry.logged {
        return String::new();
    }
    let mut line = format!("{} · {}", format_clock(entry.elapsed_min), scope_label(entry.scope_kind));
    if entry.eyepiece_mm > 0 {
        let barlow = if entry.barlow { "+2×" } else { "" };
        line.push_str(&format!(" · {}mm{barlow} ({}×)", entry.eyepiece_mm, entry.power));
    } else if entry.power > 1 {
        line.push_str(&format!(" · {}×", entry.power));
    }
    if let Some(filter) = filter_label(entry.filter) {
        line.push_str(" · ");
        line.push_str(filter);
    }
    let whole = entry.sqm_tenths / 10;
    let tenths = entry.sqm_tenths % 10;
    line.push_str(&format!(" · SQM {whole}.{tenths}"));
    line
}

const fn is_telescope(scope_kind: u8) -> u8 {
    if matches!(scope_kind, SCOPE_BIG_TUB_8 | SCOPE_LARKSPUR_80) { 1 } else { 0 }
}

const fn scope_tier(scope_kind: u8) -> u8 {
    match scope_kind {
        SCOPE_FINDER => 1,
        SCOPE_LARKSPUR_80 => 2,
        SCOPE_BIG_TUB_8 => 3,
        _ => 0,
    }
}

/// Lexicographic quality ranking: telescope beats finder/naked eye, then higher magnification,
/// then larger aperture, then darker sky (`sqm_tenths`), then purposeful optical filter.
const fn observation_rank(entry: &LogEntry) -> (u8, u16, u8, u8, u8) {
    (
        is_telescope(entry.scope_kind),
        entry.power,
        scope_tier(entry.scope_kind),
        entry.sqm_tenths,
        if entry.filter != FILTER_CLEAR { 1 } else { 0 },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        elapsed_min: u16,
        scope_kind: u8,
        eyepiece_mm: u8,
        barlow: bool,
        filter: u8,
        power: u16,
        sqm_tenths: u8,
    ) -> LogEntry {
        LogEntry { logged: true, elapsed_min, scope_kind, eyepiece_mm, barlow, filter, power, sqm_tenths }
    }

    #[test]
    fn rounded_magnification_matches_all_observatory_optics() {
        // Big Tub 8 (1200 mm focal length).
        assert_eq!(ObservingLog::rounded_magnification(1200.0, 32.0, false), 38);
        assert_eq!(ObservingLog::rounded_magnification(1200.0, 32.0, true), 75);
        assert_eq!(ObservingLog::rounded_magnification(1200.0, 9.0, false), 133);
        assert_eq!(ObservingLog::rounded_magnification(1200.0, 9.0, true), 267);

        // Larkspur 80 (600 mm focal length).
        assert_eq!(ObservingLog::rounded_magnification(600.0, 32.0, false), 19);
        assert_eq!(ObservingLog::rounded_magnification(600.0, 32.0, true), 38);
        assert_eq!(ObservingLog::rounded_magnification(600.0, 9.0, false), 67);
        assert_eq!(ObservingLog::rounded_magnification(600.0, 9.0, true), 133);

        // Invalid and boundary inputs never panic or produce garbage.
        assert_eq!(rounded_magnification(1200.0, 0.0, false), 0);
        assert_eq!(rounded_magnification(0.0, 9.0, true), 0);
        assert_eq!(rounded_magnification(-1200.0, 9.0, false), 0);
        assert_eq!(rounded_magnification(f32::NAN, 9.0, false), 0);
        assert_eq!(rounded_magnification(f32::INFINITY, 9.0, false), 0);
    }

    #[test]
    fn format_entry_renders_authentic_astronomer_log_lines() {
        let m42 = entry(13, SCOPE_BIG_TUB_8, 9, true, FILTER_UHC, 267, 211);
        assert_eq!(ObservingLog::format_entry(&m42), "20:28 · Big Tub 8 · 9mm+2× (267×) · UHC · SQM 21.1");

        let moon = entry(0, SCOPE_LARKSPUR_80, 32, false, FILTER_ND25, 19, 196);
        assert_eq!(ObservingLog::format_entry(&moon), "20:15 · Larkspur 80 · 32mm (19×) · ND25 · SQM 19.6");

        let m31 = entry(45, SCOPE_BIG_TUB_8, 32, false, FILTER_CLEAR, 38, 214);
        assert_eq!(ObservingLog::format_entry(&m31), "21:00 · Big Tub 8 · 32mm (38×) · SQM 21.4");

        // Midnight wrap: 20:15 + 225 min = 00:00, + 240 min = 00:15.
        let finder_midnight = entry(225, SCOPE_FINDER, 0, false, FILTER_CLEAR, 8, 212);
        assert_eq!(ObservingLog::format_entry(&finder_midnight), "00:00 · Finder 8x50 · 8× · SQM 21.2");

        let eye_after_midnight = entry(240, SCOPE_NAKED_EYE, 0, false, FILTER_CLEAR, 1, 215);
        assert_eq!(ObservingLog::format_entry(&eye_after_midnight), "00:15 · Naked Eye · SQM 21.5");

        assert_eq!(ObservingLog::format_entry(&LogEntry::default()), "");
    }

    #[test]
    fn record_logs_first_sighting_and_only_upgrades_on_better_detail_or_sky() {
        let mut log = ObservingLog::default();
        assert_eq!(log.summary(), (0, TARGET_COUNT));
        assert_eq!(log.logged_mask(), 0);

        // First sighting through finder returns true (even if caller forgot `logged: true`).
        let mut finder = entry(5, SCOPE_FINDER, 0, false, FILTER_CLEAR, 8, 200);
        finder.logged = false;
        assert!(log.record(12, finder));
        assert_eq!(log.summary(), (1, TARGET_COUNT));
        assert!(log.is_logged(12));
        assert_eq!(log.logged_mask(), 1u64 << 12);

        // Upgrade to Larkspur 80 32mm (19x): returns false, replaces slot.
        let lark = entry(10, SCOPE_LARKSPUR_80, 32, false, FILTER_CLEAR, 19, 205);
        assert!(!log.record(12, lark));
        assert_eq!(log.get(12), Some(&lark));

        // Upgrade to Big Tub 8 32mm (38x): higher magnification and aperture.
        let big_low = entry(14, SCOPE_BIG_TUB_8, 32, false, FILTER_CLEAR, 38, 205);
        assert!(!log.record(12, big_low));
        assert_eq!(log.get(12), Some(&big_low));

        // Cleaner sky at same optic upgrades the record.
        let big_darker = entry(20, SCOPE_BIG_TUB_8, 32, false, FILTER_CLEAR, 38, 212);
        assert!(!log.record(12, big_darker));
        assert_eq!(log.get(12), Some(&big_darker));

        // Adding a UHC filter at the same magnification and SQM upgrades the record.
        let big_uhc = entry(24, SCOPE_BIG_TUB_8, 32, false, FILTER_UHC, 38, 212);
        assert!(!log.record(12, big_uhc));
        assert_eq!(log.get(12), Some(&big_uhc));

        // Higher magnification upgrade.
        let big_hi = entry(30, SCOPE_BIG_TUB_8, 9, true, FILTER_UHC, 267, 211);
        assert!(!log.record(12, big_hi));
        assert_eq!(log.get(12), Some(&big_hi));

        // Downgrading back to finder or brighter sky never overwrites the best entry.
        assert!(!log.record(12, finder));
        assert!(!log.record(12, big_low));
        assert_eq!(log.get(12), Some(&big_hi));

        // Out-of-bounds indices are safely ignored.
        assert!(!log.record(TARGET_COUNT, big_hi));
        assert!(!log.record(99, big_hi));
        assert_eq!(log.summary(), (1, TARGET_COUNT));
    }

    #[test]
    fn summary_and_mask_cover_all_36_targets_and_sqm_conversion() {
        let mut log = ObservingLog::new();
        for idx in 0..TARGET_COUNT {
            let e = entry(idx as u16, SCOPE_BIG_TUB_8, 9, false, FILTER_CLEAR, 133, sqm_to_tenths(21.14));
            assert!(log.record(idx, e));
            assert!(!log.record(idx, e));
        }
        assert_eq!(log.summary(), (TARGET_COUNT, TARGET_COUNT));
        assert_eq!(log.logged_mask(), (1u64 << TARGET_COUNT) - 1);
        assert_eq!(sqm_to_tenths(21.14), 211);
        assert_eq!(sqm_to_tenths(21.16), 212);
        assert_eq!(sqm_to_tenths(-3.0), 0);
        assert_eq!(sqm_to_tenths(f32::NAN), 0);
        assert_eq!(sqm_to_tenths(99.9), u8::MAX);
    }
}
