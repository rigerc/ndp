import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/wave.dart';
import '../../state/cover_cache.dart';

/// Cover art from the desktop, with a seeded gradient while it loads or when
/// there is none (like the desktop's placeholder).
class CoverArt extends ConsumerWidget {
  const CoverArt({
    super.key,
    required this.coverId,
    required this.seed,
    this.size = 300,
    this.radius = 8,
    this.dimension,
  });

  /// The `coverId` of a song, album or artist; null draws the placeholder.
  final String? coverId;

  /// What the placeholder is derived from (usually the title).
  final String seed;

  /// Pixel size to ask the desktop for.
  final int size;
  final double radius;

  /// Fixed width and height; by default the widget fills its box as a square.
  final double? dimension;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = coverId;
    final Widget child;
    if (id == null) {
      child = _Placeholder(seed: seed);
    } else {
      final bytes = ref.watch(coverProvider(CoverKey(id, size)));
      child = bytes.when(
        data: (Uint8List? data) => data == null
            ? _Placeholder(seed: seed)
            : Image.memory(
                data,
                fit: BoxFit.cover,
                gaplessPlayback: true,
                errorBuilder: (_, _, _) => _Placeholder(seed: seed),
              ),
        loading: () => _Placeholder(seed: seed),
        error: (_, _) => _Placeholder(seed: seed),
      );
    }
    final clipped = ClipRRect(
      borderRadius: BorderRadius.circular(radius),
      child: child,
    );
    if (dimension != null) {
      return SizedBox(width: dimension, height: dimension, child: clipped);
    }
    return AspectRatio(aspectRatio: 1, child: clipped);
  }
}

class _Placeholder extends StatelessWidget {
  const _Placeholder({required this.seed});
  final String seed;

  @override
  Widget build(BuildContext context) {
    final hash = hashSeed(seed);
    double unit(int shift) => ((hash >>> shift) & 0xffff) / 65536.0;
    final hueA = unit(0) * 360;
    final hueB = (hueA + (0.08 + unit(32) * 0.14) * 360) % 360;
    final sat = 0.50 + unit(48) * 0.2;
    final angle = (20 + unit(16) * 140) * math.pi / 180;
    final a = HSLColor.fromAHSL(1, hueA, sat, 0.30 + unit(7) * 0.12);
    final b = HSLColor.fromAHSL(1, hueB, sat, 0.42 + unit(23) * 0.14);
    return DecoratedBox(
      decoration: BoxDecoration(
        gradient: LinearGradient(
          begin: Alignment(-math.cos(angle), -math.sin(angle)),
          end: Alignment(math.cos(angle), math.sin(angle)),
          colors: [a.toColor(), b.toColor()],
        ),
      ),
    );
  }
}
