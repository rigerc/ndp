//! Text formatting shared by the views.

use std::time::Duration;

use ndp_core::{AudioFormat, SongInfo};
use ndp_library::SongRow;

/// `3:07`, or `1:02:03` past an hour.
pub fn clock(duration: Duration) -> String {
    let secs = duration.as_secs();
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// [`clock`] for milliseconds.
pub fn clock_ms(ms: u64) -> String {
    clock(Duration::from_millis(ms))
}

/// `96 kHz` or `44.1 kHz`.
pub fn khz(sample_rate: u32) -> String {
    let khz = f64::from(sample_rate) / 1000.0;
    if (khz - khz.round()).abs() < 0.05 {
        format!("{} kHz", khz.round() as u32)
    } else {
        format!("{khz:.1} kHz")
    }
}

/// The audio quality line of Now Playing: `FLAC · 24-bit / 96 kHz`, with a note when the
/// server transcoded the stream.
pub fn quality(format: &AudioFormat) -> String {
    let mut parts = vec![format.codec.to_uppercase()];
    let detail = match format.bit_depth {
        Some(bits) if bits > 0 => format!("{bits}-bit / {}", khz(format.sample_rate)),
        _ => khz(format.sample_rate),
    };
    parts.push(detail);
    if format.transcoded {
        parts.push("transcoded".to_owned());
    }
    parts.join(" · ")
}

/// The quality line from the library's metadata (before a song is decoding).
pub fn song_quality(song: &SongInfo) -> Option<String> {
    let suffix = song.suffix.as_deref().filter(|s| !s.is_empty())?;
    let mut line = suffix.to_uppercase();
    match (song.bit_depth, song.sample_rate) {
        (Some(bits), Some(rate)) if bits > 0 && rate > 0 => {
            line.push_str(&format!(" · {bits}-bit / {}", khz(rate as u32)));
        }
        (_, Some(rate)) if rate > 0 => line.push_str(&format!(" · {}", khz(rate as u32))),
        _ => {}
    }
    Some(line)
}

/// `FLAC 24/96` for a table cell.
pub fn format_cell(row: &SongRow) -> String {
    let Some(suffix) = row.suffix.as_deref().filter(|s| !s.is_empty()) else {
        return String::new();
    };
    let mut cell = suffix.to_uppercase();
    if let (Some(bits), Some(rate)) = (row.bit_depth, row.sample_rate)
        && bits > 0
        && rate > 0
    {
        let rate = f64::from(rate as u32) / 1000.0;
        let rate = if (rate - rate.round()).abs() < 0.05 {
            format!("{}", rate.round() as u32)
        } else {
            format!("{rate:.1}")
        };
        cell.push_str(&format!(" {bits}/{rate}"));
    }
    cell
}

/// `3 songs`, `1 song`.
pub fn count(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `artist · album`, skipping missing parts.
pub fn artist_album(artist: Option<&str>, album: Option<&str>) -> String {
    [artist, album]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// A total length for a list: `48 min` or `1 h 12 min`.
pub fn total_time(seconds: f64) -> String {
    let minutes = (seconds.max(0.0) / 60.0).round() as u64;
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, m) => format!("{h} h {m} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_formats_minutes_and_hours() {
        assert_eq!(clock_ms(187_000), "3:07");
        assert_eq!(clock_ms(3_723_000), "1:02:03");
        assert_eq!(clock_ms(0), "0:00");
    }

    #[test]
    fn quality_line_matches_the_mockup() {
        let f = AudioFormat {
            codec: "flac".into(),
            sample_rate: 96_000,
            bit_depth: Some(24),
            channels: 2,
            transcoded: false,
        };
        assert_eq!(quality(&f), "FLAC · 24-bit / 96 kHz");
        let f = AudioFormat {
            sample_rate: 44_100,
            transcoded: true,
            bit_depth: None,
            ..f
        };
        assert_eq!(quality(&f), "FLAC · 44.1 kHz · transcoded");
    }

    #[test]
    fn total_time_reads_naturally() {
        assert_eq!(total_time(48.0 * 60.0), "48 min");
        assert_eq!(total_time(72.0 * 60.0), "1 h 12 min");
        assert_eq!(total_time(0.0), "0 min");
    }

    #[test]
    fn counts_pluralize() {
        assert_eq!(count(1, "album", "albums"), "1 album");
        assert_eq!(count(0, "album", "albums"), "0 albums");
    }
}
