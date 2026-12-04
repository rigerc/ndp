//! Pure, seeded generators for waveform bars and placeholder cover art.
//!
//! The same seed always gives the same result, so a song keeps its waveform and an
//! album keeps its placeholder across runs and screens.

/// FNV-1a hash of `seed`.
pub fn hash_seed(seed: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in seed.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// A value in `0.0..1.0` taken from `bits` of `hash`.
fn unit(hash: u64, shift: u32) -> f32 {
    ((hash >> shift) & 0xffff) as f32 / 65536.0
}

/// Bar heights for a waveform, each in `0.14..=0.95` of the full height.
///
/// This is the mockup's formula, with the phases offset by `seed`.
pub fn wave_bars(seed: &str, count: usize) -> Vec<f32> {
    let hash = hash_seed(seed);
    let (p1, p2, p3) = (
        unit(hash, 0) * std::f32::consts::TAU,
        unit(hash, 16) * std::f32::consts::TAU,
        unit(hash, 32) * std::f32::consts::TAU,
    );
    (0..count)
        .map(|i| {
            let i = i as f32;
            let height = 14.0
                + 63.0 * ((i * 0.39 + p1).sin() * (i * 0.12 + p2).cos()).abs()
                + 18.0 * (i * 1.77 + p3).sin().abs();
            height / 100.0
        })
        .collect()
}

/// A two-stop gradient for a placeholder cover. Hues are in `0.0..1.0`, as GPUI's `hsla` wants.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverSpec {
    /// Gradient angle in degrees.
    pub angle: f32,
    /// Hue of the first stop.
    pub hue_a: f32,
    /// Hue of the second stop.
    pub hue_b: f32,
    /// Saturation of both stops.
    pub saturation: f32,
    /// Lightness of the first stop.
    pub light_a: f32,
    /// Lightness of the second stop.
    pub light_b: f32,
}

/// The placeholder gradient for `seed`.
pub fn cover_spec(seed: &str) -> CoverSpec {
    let hash = hash_seed(seed);
    let hue_a = unit(hash, 0);
    CoverSpec {
        angle: 20.0 + unit(hash, 16) * 140.0,
        hue_a,
        hue_b: (hue_a + 0.08 + unit(hash, 32) * 0.14).fract(),
        saturation: 0.50 + unit(hash, 48) * 0.2,
        light_a: 0.30 + unit(hash >> 7, 0) * 0.12,
        light_b: 0.42 + unit(hash >> 7, 16) * 0.14,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_is_deterministic_and_seed_dependent() {
        assert_eq!(wave_bars("song-1", 64), wave_bars("song-1", 64));
        assert_ne!(wave_bars("song-1", 64), wave_bars("song-2", 64));
    }

    #[test]
    fn wave_has_requested_length_and_range() {
        let bars = wave_bars("Harbour Lights", 56);
        assert_eq!(bars.len(), 56);
        assert!(bars.iter().all(|h| (0.14..=0.95).contains(h)));
        assert!(wave_bars("x", 0).is_empty());
    }

    #[test]
    fn cover_is_deterministic_and_in_range() {
        let spec = cover_spec("Night Ferry");
        assert_eq!(spec, cover_spec("Night Ferry"));
        assert_ne!(spec, cover_spec("Glass Coast"));
        assert!((20.0..=160.0).contains(&spec.angle));
        assert!((0.0..1.0).contains(&spec.hue_a) && (0.0..1.0).contains(&spec.hue_b));
        assert!(spec.light_a < spec.light_b + 0.3 && spec.light_a > 0.25);
    }

    #[test]
    fn hash_matches_known_fnv_vector() {
        assert_eq!(hash_seed(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash_seed("a"), 0xaf63_dc4c_8601_ec8c);
    }
}
