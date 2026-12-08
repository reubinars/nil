//! File info: what the library knows about a track's file or an album's files, as the
//! dialog's rows. A value the library doesn't know leaves its row out.

use std::path::Path;
use std::time::Duration;

use bp_core::{SourceFormat, SourceKind};

use crate::backend::AlbumId;
use crate::backend::index::album_folder;
use crate::fmt::{duration, khz_short, minutes};
use crate::views::file_info::{FileInfoData, InfoRow};

use super::menu_actions::Origin;
use super::{Dialog, Model};

const KIB: f64 = 1024.0;
const MIB: f64 = 1024.0 * KIB;
const GIB: f64 = 1024.0 * MIB;
/// From this many MB a size drops its decimal.
const WHOLE_MB_FROM: f64 = 100.0;

impl Model {
    /// Opens File info for the track at `path`. A library track's values come from
    /// the library; a file outside it is read for its format and length, and
    /// `listed_length`, what its playlist or the queue says, stands in for a length
    /// the file doesn't give.
    pub(super) fn track_file_info(&mut self, path: &Path, listed_length: Option<Duration>) {
        let size = self.library.file_size(path);
        let (title, source, length) = match self.catalog().get(path) {
            Some(t) => (t.item.title.clone(), Some(t.item.source), t.item.duration),
            None => {
                let probed = bp_decode::open(path).ok();
                let title = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let length = probed.as_ref().and_then(|s| s.duration());
                (
                    title,
                    probed.map(|s| s.format()),
                    length.or(listed_length).unwrap_or_default(),
                )
            }
        };
        let album = self.album_of(path);
        self.dialog = Some(Dialog::FileInfo(FileInfoData {
            title,
            subtitle: album
                .as_ref()
                .map(|a| format!("{} · {}", a.artist, a.title))
                .unwrap_or_default(),
            album: album.map(|a| a.id),
            rows: track_rows(path, source.as_ref(), length, size),
        }));
    }

    /// The length a playlist row or a queue row already knows, for a file the library
    /// doesn't.
    pub(super) fn listed_length(&self, origin: &Origin, row: usize) -> Option<Duration> {
        match origin {
            Origin::Playlist(name) => match &self.playlist {
                Some(p) if p.name == *name => p
                    .loaded
                    .as_ref()
                    .ok()?
                    .file
                    .get(row)?
                    .duration_s
                    .map(Duration::from_secs),
                _ => None,
            },
            Origin::Queue => self
                .now_playing
                .queue()
                .get(row)
                .map(|i| i.duration)
                .filter(|d| !d.is_zero()),
            _ => None,
        }
    }

    /// Opens File info for album `id`.
    pub(super) fn album_file_info(&mut self, id: AlbumId) {
        let Some(album) = self.library.album(id) else {
            return;
        };
        let tracks = self.library.tracks(id);
        let files: Vec<(&Path, SourceFormat, Option<u64>)> = tracks
            .iter()
            .map(|t| (t.path.as_path(), t.source, self.library.file_size(&t.path)))
            .collect();
        let rows = album_rows(&files, album.duration);
        self.dialog = Some(Dialog::FileInfo(FileInfoData {
            title: album.title,
            subtitle: album.artist,
            album: Some(id),
            rows,
        }));
    }

    /// File info closed.
    pub(super) fn close_file_info(&mut self) {
        if matches!(self.dialog, Some(Dialog::FileInfo(_))) {
            self.dialog = None;
        }
    }
}

fn row(label: &'static str, value: String) -> InfoRow {
    InfoRow {
        label,
        value,
        path: false,
    }
}

fn path_row(label: &'static str, path: &Path) -> InfoRow {
    InfoRow {
        label,
        value: path.display().to_string(),
        path: true,
    }
}

/// A track's rows: format, resolution, bitrate, duration, size and path. A format
/// the file couldn't be read for leaves out its format and resolution.
fn track_rows(
    path: &Path,
    source: Option<&SourceFormat>,
    length: Duration,
    size: Option<u64>,
) -> Vec<InfoRow> {
    let mut v = Vec::new();
    if let Some(f) = source {
        v.push(row("Format", format_name(f)));
        v.push(row("Resolution", resolution(f)));
    }
    if let Some(b) = size.and_then(|s| bitrate(s, length)) {
        v.push(row("Bitrate", b));
    }
    if !length.is_zero() {
        v.push(row("Duration", duration(length)));
    }
    if let Some(s) = size {
        v.push(row("Size", bytes(s)));
    }
    v.push(path_row("Path", path));
    v
}

/// An album's rows from its files: format, resolution, tracks, duration, size and
/// folder. A format or resolution its files don't share is "Mixed"; the size is left
/// out unless every file's is known.
fn album_rows(files: &[(&Path, SourceFormat, Option<u64>)], length: Duration) -> Vec<InfoRow> {
    let Some(&(first, ..)) = files.first() else {
        return Vec::new();
    };
    let shared = |f: fn(&SourceFormat) -> String| {
        let mut values = files.iter().map(|(_, s, _)| f(s));
        let one = values.next().unwrap_or_default();
        if values.all(|v| v == one) {
            one
        } else {
            "Mixed".to_owned()
        }
    };
    let mut v = vec![
        row("Format", shared(format_name)),
        row("Resolution", shared(resolution)),
        row("Tracks", files.len().to_string()),
    ];
    if !length.is_zero() {
        v.push(row("Duration", minutes(length)));
    }
    let sizes: Option<u64> = files.iter().map(|(.., s)| *s).sum();
    if let Some(s) = sizes {
        v.push(row("Size", bytes(s)));
    }
    if let Some(dir) = first.parent() {
        v.push(path_row("Folder", album_folder(dir).0));
    }
    v
}

/// `FLAC`, `DSD (DSF)`.
fn format_name(f: &SourceFormat) -> String {
    match f.kind {
        SourceKind::Dsd { .. } => format!("DSD ({})", f.codec),
        SourceKind::Pcm { .. } => f.codec.to_string(),
    }
}

/// `24-bit · 96 kHz`, `32-bit float · 48 kHz`, `1-bit · 2.8224 MHz`; a lossy file
/// has only its rate.
fn resolution(f: &SourceFormat) -> String {
    match f.kind {
        _ if f.codec.is_lossy() => format!("{} kHz", khz_short(f.sample_rate)),
        SourceKind::Pcm { bits, float } => {
            let float = if float { " float" } else { "" };
            format!("{bits}-bit{float} · {} kHz", khz_short(f.sample_rate))
        }
        SourceKind::Dsd { .. } => format!("1-bit · {} MHz", f64::from(f.sample_rate) / 1e6),
    }
}

/// The file's average bitrate, `1,411 kbps`; `None` for a file with no length.
fn bitrate(size: u64, length: Duration) -> Option<String> {
    let secs = length.as_secs_f64();
    if secs <= 0.0 {
        return None;
    }
    let kbps = (size as f64 * 8.0 / secs / 1000.0).round();
    let kbps = kbps as u64;
    Some(format!("{} kbps", thousands(kbps)))
}

/// `1,411`.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A size as Windows shows it, in units of 1024: `20 KB`, `30.0 MB`, `150 MB`,
/// `2.31 GB`. Each unit is chosen after rounding, so 99.97 MB reads `100 MB`.
fn bytes(n: u64) -> String {
    let n = n as f64;
    let kb = (n / KIB).round().max(1.0);
    if kb < KIB {
        return format!("{kb:.0} KB");
    }
    let mb = n / MIB;
    if (mb * 10.0).round() / 10.0 < WHOLE_MB_FROM {
        format!("{mb:.1} MB")
    } else if mb.round() < KIB {
        format!("{mb:.0} MB")
    } else {
        format!("{:.2} GB", n / GIB)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bp_core::Codec;

    use super::*;

    fn dsd(multiple: u16) -> SourceFormat {
        SourceFormat {
            codec: Codec::Dsf,
            sample_rate: 2_822_400 * u32::from(multiple) / 64,
            channels: 2,
            kind: SourceKind::Dsd { multiple },
        }
    }

    fn pcm(bits: u8, rate: u32, float: bool) -> SourceFormat {
        SourceFormat {
            codec: Codec::Flac,
            sample_rate: rate,
            channels: 2,
            kind: SourceKind::Pcm { bits, float },
        }
    }

    fn value(rows: &[InfoRow], label: &str) -> Option<String> {
        rows.iter()
            .find(|r| r.label == label)
            .map(|r| r.value.clone())
    }

    #[test]
    fn a_dsd_track_names_dsd_and_its_rate() {
        // 70,560,000 bytes over 100 s.
        let rows = track_rows(
            Path::new("/m/a.dsf"),
            Some(&dsd(64)),
            Duration::from_secs(100),
            Some(70_560_000),
        );
        assert_eq!(value(&rows, "Format").as_deref(), Some("DSD (DSF)"));
        assert_eq!(
            value(&rows, "Resolution").as_deref(),
            Some("1-bit · 2.8224 MHz")
        );
        assert_eq!(value(&rows, "Bitrate").as_deref(), Some("5,645 kbps"));
    }

    #[test]
    fn a_file_that_cannot_be_read_leaves_its_format_out() {
        let rows = track_rows(Path::new("/old/a.wav"), None, Duration::ZERO, None);
        let labels: Vec<&str> = rows.iter().map(|r| r.label).collect();
        assert_eq!(labels, ["Path"]);
    }

    #[test]
    fn a_float_track_says_float() {
        assert_eq!(resolution(&pcm(32, 48_000, true)), "32-bit float · 48 kHz");
    }

    #[test]
    fn sizes_read_as_windows_shows_them() {
        assert_eq!(bytes(31_457_280), "30.0 MB");
        assert_eq!(bytes(157_286_400), "150 MB");
        assert_eq!(bytes(2_480_000_000), "2.31 GB");
    }

    #[test]
    fn a_size_picks_its_unit_after_rounding() {
        assert_eq!(bytes(20_000), "20 KB");
        assert_eq!(bytes(100), "1 KB");
        assert_eq!(bytes(1_048_500), "1.0 MB");
        // 99.95 MiB.
        assert_eq!(bytes(104_810_000), "100 MB");
        // 1023.6 MiB.
        assert_eq!(bytes(1_073_300_000), "1.00 GB");
    }

    #[test]
    fn an_album_of_mixed_files_says_mixed() {
        let a = PathBuf::from("/m/X/CD1/a.flac");
        let b = PathBuf::from("/m/X/CD2/b.flac");
        let files = [
            (a.as_path(), pcm(24, 96_000, false), Some(1)),
            (b.as_path(), pcm(16, 44_100, false), Some(2)),
        ];
        let rows = album_rows(&files, Duration::from_secs(600));
        assert_eq!(value(&rows, "Format").as_deref(), Some("FLAC"));
        assert_eq!(value(&rows, "Resolution").as_deref(), Some("Mixed"));
        // A disc folder is part of its album's folder.
        assert_eq!(value(&rows, "Folder").as_deref(), Some("/m/X"));
    }
}
