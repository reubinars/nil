//! Display labels for formats, devices and durations.

use std::time::Duration;

use bp_core::{PathKind, PlaybackPath, SampleEncoding, SourceFormat, SourceKind};

use crate::backend::QueueItem;
use crate::state::now_playing::{Badge, NowPlaying};

/// kHz with a trailing `.0` dropped: `44.1`, `192`, `352.8`.
pub fn khz_short(rate: u32) -> String {
    let s = format!("{:.1}", f64::from(rate) / 1000.0);
    s.strip_suffix(".0").map(str::to_owned).unwrap_or(s)
}

/// Compact label: `24/192`, `32f/48`, `DSD64`, `AAC/44.1`.
pub fn short_format(f: &SourceFormat) -> String {
    match f.kind {
        _ if f.codec.is_lossy() => format!("{}/{}", f.codec, khz_short(f.sample_rate)),
        SourceKind::Pcm { bits, float } => {
            let f_mark = if float { "f" } else { "" };
            format!("{bits}{f_mark}/{}", khz_short(f.sample_rate))
        }
        SourceKind::Dsd { multiple } => format!("DSD{multiple}"),
    }
}

/// `FLAC 24bit 192.0kHz ▸ DAC A 32bit ▸ Exclusive ▸ Bit-perfect`.
pub fn signal_path(np: &NowPlaying, item: &QueueItem, device: &str) -> String {
    // Until `TrackStarted`, the path may still be the previous track's.
    let head = match np.path.as_ref().filter(|p| p.source == item.source) {
        Some(path) => format!(
            "{} ▸ {} ▸ Exclusive",
            long_source(&path.source),
            device_label(device, path)
        ),
        None => format!("{} ▸ {device} ▸ Exclusive", long_source(&item.source)),
    };
    match &np.badge {
        Badge::BitPerfect => format!("{head} ▸ Bit-perfect"),
        Badge::NotBitPerfect { cause } => format!("{head} ▸ Not bit-perfect: {cause}"),
        Badge::Opening | Badge::Idle => head,
    }
}

/// Detailed label: `FLAC 24bit 192.0kHz`, `DSF DSD128 5.6MHz`, `AAC 44.1kHz lossy`.
pub fn long_source(f: &SourceFormat) -> String {
    match f.kind {
        _ if f.codec.is_lossy() => format!(
            "{} {:.1}kHz lossy",
            f.codec,
            f64::from(f.sample_rate) / 1000.0
        ),
        SourceKind::Pcm { bits, .. } => format!(
            "{} {bits}bit {:.1}kHz",
            f.codec,
            f64::from(f.sample_rate) / 1000.0
        ),
        SourceKind::Dsd { multiple } => format!(
            "{} DSD{multiple} {:.1}MHz",
            f.codec,
            f64::from(f.sample_rate) / 1e6
        ),
    }
}

/// Device name plus the stream the device receives: `DAC A 32bit`, `DAC A DoP`.
pub fn device_label(name: &str, path: &PlaybackPath) -> String {
    let stream = match (path.kind, path.device.encoding) {
        (PathKind::Dop, _) => "DoP".to_owned(),
        (_, SampleEncoding::Int { container, .. }) => format!("{container}bit"),
        (_, SampleEncoding::Float32) => "32f".to_owned(),
    };
    format!("{name} {stream}")
}

/// `m:ss`, or `h:mm:ss` from one hour up.
pub fn duration(d: Duration) -> String {
    let s = d.as_secs();
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// A length in whole minutes, rounded: `25 min`; anything shorter than a minute is
/// `1 min`.
pub fn minutes(d: Duration) -> String {
    let m = ((d.as_secs() + 30) / 60).max(1);
    format!("{m} min")
}

/// When a playlist was last changed, `age` ago: "Edited just now", "Edited 5 minutes
/// ago", "Edited yesterday", "Edited 3 months ago".
pub fn edited(age: Duration) -> String {
    let s = age.as_secs();
    let (min, hour, day) = (60, 3600, 86_400);
    let ago = |n: u64, unit: &str| {
        let plural = if n == 1 { "" } else { "s" };
        format!("Edited {n} {unit}{plural} ago")
    };
    match s {
        _ if s < min => "Edited just now".to_owned(),
        _ if s < hour => ago(s / min, "minute"),
        _ if s < day => ago(s / hour, "hour"),
        _ if s < 2 * day => "Edited yesterday".to_owned(),
        _ if s < 30 * day => ago(s / day, "day"),
        _ if s < 365 * day => ago(s / (30 * day), "month"),
        _ => ago(s / (365 * day), "year"),
    }
}

/// A length in hours and whole minutes, rounded: `3 h 2 min`; under an hour, as
/// [`minutes`].
pub fn hours_minutes(d: Duration) -> String {
    let m = ((d.as_secs() + 30) / 60).max(1);
    if m < 60 {
        format!("{m} min")
    } else {
        format!("{} h {} min", m / 60, m % 60)
    }
}

/// Placeholder-art initials: first letters of the first two words starting
/// with an uppercase letter; failing two of those, of the first two words
/// starting with any letter; else the first two characters; `?` if empty.
/// Uppercased.
pub fn initials(title: &str) -> String {
    let firsts: Vec<char> = title
        .split_whitespace()
        .filter_map(|w| w.chars().next().filter(|c| c.is_alphabetic()))
        .collect();
    let upper: Vec<char> = firsts
        .iter()
        .copied()
        .filter(|c| c.is_uppercase())
        .collect();
    let pick = if upper.len() >= 2 { upper } else { firsts };
    let letters: String = pick
        .into_iter()
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if !letters.is_empty() {
        return letters;
    }
    let first_two: String = title
        .chars()
        .filter(|c| !c.is_whitespace())
        .take(2)
        .collect();
    if first_two.is_empty() {
        "?".to_owned()
    } else {
        first_two
    }
}

/// The compact tag shown on a tile, from an album's format summary: `FLAC 24/192` →
/// `24/192`, `DSF DSD64` → `DSD64`, `AAC AAC/44.1` → `AAC`, `Mixed` stays.
pub fn format_tag(summary: &str) -> String {
    let Some((codec, rest)) = summary.split_once(' ') else {
        return summary.to_owned();
    };
    if rest.starts_with(&format!("{codec}/")) {
        codec.to_owned()
    } else {
        rest.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bp_core::{Codec, DeviceFormat};

    #[test]
    fn edited_says_how_long_ago_in_the_largest_whole_unit() {
        let cases = [
            (0, "Edited just now"),
            (59, "Edited just now"),
            (60, "Edited 1 minute ago"),
            (5 * 60, "Edited 5 minutes ago"),
            (3 * 3600, "Edited 3 hours ago"),
            (30 * 3600, "Edited yesterday"),
            (3 * 86_400, "Edited 3 days ago"),
            (100 * 86_400, "Edited 3 months ago"),
            (800 * 86_400, "Edited 2 years ago"),
        ];
        for (secs, text) in cases {
            assert_eq!(edited(Duration::from_secs(secs)), text, "{secs}s");
        }
    }

    fn pcm(codec: Codec, rate: u32, bits: u8) -> SourceFormat {
        SourceFormat {
            codec,
            sample_rate: rate,
            channels: 2,
            kind: SourceKind::Pcm { bits, float: false },
        }
    }
    fn float(codec: Codec, rate: u32) -> SourceFormat {
        SourceFormat {
            kind: SourceKind::Pcm {
                bits: 32,
                float: true,
            },
            ..pcm(codec, rate, 32)
        }
    }
    fn dsd(codec: Codec, multiple: u16) -> SourceFormat {
        SourceFormat {
            codec,
            sample_rate: 2_822_400 * u32::from(multiple) / 64,
            channels: 2,
            kind: SourceKind::Dsd { multiple },
        }
    }
    const INT32_24: SampleEncoding = SampleEncoding::Int {
        container: 32,
        valid: 24,
    };
    fn path(encoding: SampleEncoding, kind: PathKind) -> PlaybackPath {
        PlaybackPath {
            source: pcm(Codec::Flac, 96_000, 24),
            device: DeviceFormat {
                sample_rate: 96_000,
                channels: 2,
                encoding,
            },
            kind,
        }
    }

    #[test]
    fn short_format_labels() {
        assert_eq!(short_format(&pcm(Codec::Flac, 192_000, 24)), "24/192");
        assert_eq!(short_format(&pcm(Codec::Flac, 44_100, 16)), "16/44.1");
        assert_eq!(short_format(&pcm(Codec::Wav, 352_800, 24)), "24/352.8");
        assert_eq!(short_format(&float(Codec::Wav, 48_000)), "32f/48");
        assert_eq!(short_format(&dsd(Codec::Dsf, 64)), "DSD64");
    }

    #[test]
    fn aac_labels() {
        let aac = pcm(Codec::Aac, 44_100, 24);
        assert_eq!(short_format(&aac), "AAC/44.1");
        assert_eq!(long_source(&aac), "AAC 44.1kHz lossy");
    }

    #[test]
    fn long_source_labels() {
        assert_eq!(
            long_source(&pcm(Codec::Flac, 192_000, 24)),
            "FLAC 24bit 192.0kHz"
        );
        assert_eq!(
            long_source(&pcm(Codec::Alac, 44_100, 16)),
            "ALAC 16bit 44.1kHz"
        );
        assert_eq!(long_source(&dsd(Codec::Dsf, 128)), "DSF DSD128 5.6MHz");
    }

    #[test]
    fn device_labels() {
        assert_eq!(
            device_label("DAC A", &path(INT32_24, PathKind::Padded { pad_bits: 8 })),
            "DAC A 32bit"
        );
        assert_eq!(
            device_label("DAC A", &path(INT32_24, PathKind::Dop)),
            "DAC A DoP"
        );
        assert_eq!(
            device_label("DAC B", &path(SampleEncoding::Float32, PathKind::Native)),
            "DAC B 32f"
        );
    }

    #[test]
    fn durations_and_initials() {
        assert_eq!(duration(Duration::from_secs(562)), "9:22");
        assert_eq!(duration(Duration::from_secs(3723)), "1:02:03");
    }

    #[test]
    fn hours_minutes_show_hours_from_an_hour_up() {
        let m = |s| hours_minutes(Duration::from_secs(s));
        assert_eq!(m(10), "1 min");
        assert_eq!(m(59 * 60 + 29), "59 min");
        assert_eq!(m(59 * 60 + 30), "1 h 0 min");
        assert_eq!(m(3 * 3600 + 2 * 60 + 10), "3 h 2 min");
    }

    #[test]
    fn minutes_round_to_the_nearest_and_never_show_zero() {
        assert_eq!(minutes(Duration::from_secs(1500)), "25 min");
        assert_eq!(minutes(Duration::from_secs(89)), "1 min");
        assert_eq!(minutes(Duration::from_secs(90)), "2 min");
        assert_eq!(minutes(Duration::from_secs(4500)), "75 min");
        assert_eq!(minutes(Duration::from_secs(20)), "1 min");
        assert_eq!(initials("Kind of Blue"), "KB");
        assert_eq!(initials("in a silent way"), "IA");
        assert_eq!(initials("The Dark Side of the Moon"), "TD");
        assert_eq!(initials("Kid A"), "KA");
        assert_eq!(initials("1999"), "19");
        assert_eq!(initials(""), "?");
    }

    #[test]
    fn format_tag_shortens_summaries() {
        assert_eq!(format_tag("FLAC 24/192"), "24/192");
        assert_eq!(format_tag("DSF DSD64"), "DSD64");
        assert_eq!(format_tag("AAC AAC/44.1"), "AAC");
        assert_eq!(format_tag("Mixed"), "Mixed");
    }
}
