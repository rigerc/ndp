import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/format.dart';
import '../../core/wave.dart';
import '../../data/remote/events.dart';
import '../../data/remote/position.dart';
import '../../state/session.dart';
import '../../l10n/app_localizations.dart';
import '../theme.dart';

/// The waveform seek bar. Bars are seeded from the song id (the desktop's
/// generator), the position moves locally between anchors, and a tap or drag
/// seeks the desktop.
class WaveSeekBar extends ConsumerStatefulWidget {
  const WaveSeekBar({
    super.key,
    required this.songId,
    required this.durationMs,
    required this.anchor,
    required this.onSeek,
    this.barCount = 56,
  });

  final String songId;
  final int durationMs;
  final PositionAnchor anchor;
  final ValueChanged<int> onSeek;
  final int barCount;

  @override
  ConsumerState<WaveSeekBar> createState() => _WaveSeekBarState();
}

class _WaveSeekBarState extends ConsumerState<WaveSeekBar> {
  Timer? _timer;
  double? _drag; // 0..1 while the finger is down
  int _nowMs = 0;

  @override
  void initState() {
    super.initState();
    _nowMs = ref.read(nowMsProvider)();
    _timer = Timer.periodic(const Duration(milliseconds: 200), (_) {
      if (!mounted) return;
      setState(() => _nowMs = ref.read(nowMsProvider)());
    });
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  int get _positionMs => interpolatePosition(
    widget.anchor,
    localNowMs: _nowMs,
    clockOffsetMs: ref.read(clockSyncProvider).offsetMs,
    durationMs: widget.durationMs,
  );

  double get _fraction => widget.durationMs <= 0
      ? 0
      : (_drag ?? _positionMs / widget.durationMs).clamp(0.0, 1.0);

  void _update(Offset local, double width) {
    setState(() => _drag = (local.dx / width).clamp(0.0, 1.0));
  }

  void _commit() {
    final fraction = _drag;
    setState(() => _drag = null);
    if (fraction != null && widget.durationMs > 0) {
      widget.onSeek((fraction * widget.durationMs).round());
    }
  }

  @override
  Widget build(BuildContext context) {
    final bars = waveBars(widget.songId, widget.barCount);
    final shownMs = _drag == null
        ? _positionMs
        : (_drag! * widget.durationMs).round();
    return Column(
      children: [
        LayoutBuilder(
          builder: (context, box) => Semantics(
            label: AppLocalizations.of(context).playbackPosition,
            value: formatMs(shownMs),
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTapDown: (d) => _update(d.localPosition, box.maxWidth),
              onTapUp: (_) => _commit(),
              onTapCancel: () => setState(() => _drag = null),
              onHorizontalDragStart: (d) =>
                  _update(d.localPosition, box.maxWidth),
              onHorizontalDragUpdate: (d) =>
                  _update(d.localPosition, box.maxWidth),
              onHorizontalDragEnd: (_) => _commit(),
              child: SizedBox(
                height: 43,
                width: double.infinity,
                child: CustomPaint(
                  painter: _WavePainter(
                    bars: bars,
                    fraction: _fraction,
                    heard: SegueColors.actionDark,
                    rest: SegueColors.controlLine,
                    cursor: SegueColors.white,
                  ),
                ),
              ),
            ),
          ),
        ),
        const SizedBox(height: 4),
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(formatMs(shownMs), style: _timeStyle(context)),
            Text(formatMs(widget.durationMs), style: _timeStyle(context)),
          ],
        ),
      ],
    );
  }

  TextStyle _timeStyle(BuildContext context) => const TextStyle(
    color: SegueColors.darkMuted,
    fontSize: 11,
    fontFeatures: [FontFeature.tabularFigures()],
  );
}

class _WavePainter extends CustomPainter {
  _WavePainter({
    required this.bars,
    required this.fraction,
    required this.heard,
    required this.rest,
    required this.cursor,
  });

  final List<double> bars;
  final double fraction;
  final Color heard;
  final Color rest;
  final Color cursor;

  @override
  void paint(Canvas canvas, Size size) {
    const gap = 2.0;
    final n = bars.length;
    final barWidth = ((size.width - gap * (n - 1)) / n).clamp(1.0, 40.0);
    final done = (fraction * n).round();
    for (var i = 0; i < n; i++) {
      final h = size.height * bars[i];
      final x = i * (barWidth + gap);
      final rect = RRect.fromRectAndRadius(
        Rect.fromLTWH(x, (size.height - h) / 2, barWidth, h),
        const Radius.circular(2),
      );
      canvas.drawRRect(rect, Paint()..color = i < done ? heard : rest);
    }
    final cx = fraction * size.width;
    canvas.drawLine(
      Offset(cx, 4),
      Offset(cx, size.height - 4),
      Paint()
        ..color = cursor
        ..strokeWidth = 1,
    );
  }

  @override
  bool shouldRepaint(_WavePainter old) =>
      old.fraction != fraction || old.bars != bars;
}
