import 'events.dart';

/// Estimates the offset between the phone's clock and the desktop's.
///
/// Anchors carry the desktop's wall clock, so a phone whose clock is off
/// would draw the seek bar ahead or behind. The offset is `phone - desktop`.
/// The HTTP `Date` header gives a first guess (whole seconds); every anchor
/// then can only lower it: an anchor was made before it arrived, so
/// `arrival - atUnixMs` is at least the true offset.
class ClockSync {
  int _offsetMs = 0;
  bool _known = false;

  int get offsetMs => _offsetMs;

  /// Seeds the estimate from a response's `Date` header received at
  /// [localNowMs].
  void observeDate(DateTime? serverDate, int localNowMs) {
    if (serverDate == null || _known) return;
    // The header is truncated to the second: the real time is in
    // [date, date + 1 s). Take the middle.
    _offsetMs = localNowMs - (serverDate.millisecondsSinceEpoch + 500);
    _known = true;
  }

  /// Learns from an anchor that arrived at [localNowMs].
  void observeAnchor(PositionAnchor anchor, int localNowMs) {
    if (anchor.atUnixMs <= 0) return;
    final candidate = localNowMs - anchor.atUnixMs;
    if (!_known || candidate < _offsetMs) {
      _offsetMs = candidate;
      _known = true;
    }
  }
}

/// The playback position at the phone's [localNowMs], for the seek bar.
///
/// Never negative and never past [durationMs] when it is known.
int interpolatePosition(
  PositionAnchor anchor, {
  required int localNowMs,
  int clockOffsetMs = 0,
  int? durationMs,
}) {
  var position = anchor.positionMs;
  if (anchor.rate > 0) {
    final desktopNow = localNowMs - clockOffsetMs;
    final elapsed = desktopNow - anchor.atUnixMs;
    if (elapsed > 0) position += (elapsed * anchor.rate).round();
  }
  if (durationMs != null && durationMs > 0 && position > durationMs) {
    position = durationMs;
  }
  return position < 0 ? 0 : position;
}
