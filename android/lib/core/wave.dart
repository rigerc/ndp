import 'dart:convert';
import 'dart:math' as math;

/// FNV-1a (64 bit) of the UTF-8 bytes of [seed], the same hash the desktop
/// uses (`crates/ui/src/generate.rs`). Dart integers wrap at 64 bits.
int hashSeed(String seed) {
  var hash = 0xcbf29ce484222325;
  for (final byte in utf8.encode(seed)) {
    hash ^= byte;
    hash *= 0x100000001b3;
  }
  return hash;
}

double _unit(int hash, int shift) => ((hash >>> shift) & 0xffff) / 65536.0;

/// Bar heights in `0.14..0.95`, the mockup's formula with phases offset by
/// the seed. Matches `wave_bars` on the desktop.
List<double> waveBars(String seed, int count) {
  final hash = hashSeed(seed);
  const tau = math.pi * 2;
  final p1 = _unit(hash, 0) * tau;
  final p2 = _unit(hash, 16) * tau;
  final p3 = _unit(hash, 32) * tau;
  return List<double>.generate(count, (i) {
    final height =
        14.0 +
        63.0 * (math.sin(i * 0.39 + p1) * math.cos(i * 0.12 + p2)).abs() +
        18.0 * math.sin(i * 1.77 + p3).abs();
    return height / 100.0;
  }, growable: false);
}
