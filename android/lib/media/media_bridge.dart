import 'dart:async';

import 'package:audio_service/audio_service.dart';
import 'package:flutter/widgets.dart' show Locale;
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../data/remote/position.dart';
import '../l10n/app_localizations.dart';
import '../state/session.dart';
import 'remote_handler.dart';

/// The two things only Kotlin can do (see `MainActivity.kt`).
abstract class MediaPlatform {
  /// Plays about a second of silence so Android routes media buttons
  /// (Bluetooth, headset) to this app's session.
  Future<void> claimMediaButtons();

  /// Asks for the notification permission (Android 13 and newer) and
  /// returns whether it is granted.
  Future<bool> requestNotificationPermission();
}

class MethodChannelMediaPlatform implements MediaPlatform {
  static const _channel = MethodChannel('segue/media');

  @override
  Future<void> claimMediaButtons() async {
    try {
      await _channel.invokeMethod<void>('claimMediaButtons');
    } on PlatformException {
      // Buttons then only work while another session does not own them.
    }
  }

  @override
  Future<bool> requestNotificationPermission() async {
    try {
      return await _channel.invokeMethod<bool>(
            'requestNotificationPermission',
          ) ??
          false;
    } on PlatformException {
      return false;
    }
  }
}

/// Starts and stops the media session; tests replace it.
abstract class MediaSession {
  Future<void> start(MediaActions actions);
  void publish(Session session, Duration position);
  Future<void> stop();
}

class AudioServiceMediaSession implements MediaSession {
  AudioServiceMediaSession(this._platform);

  final MediaPlatform _platform;
  RemoteHandler? _handler;
  MediaActions? _actions;
  bool _starting = false;

  @override
  Future<void> start(MediaActions actions) async {
    _actions = actions;
    if (_handler != null || _starting) return;
    _starting = true;
    try {
      await _platform.requestNotificationPermission();
      final strings = lookupAppLocalizations(const Locale('en'));
      _handler = await AudioService.init(
        builder: () => RemoteHandler(_Forward(() => _actions)),
        config: AudioServiceConfig(
          androidNotificationChannelId: 'nl.bsgb.ndp.remote',
          androidNotificationChannelName: strings.mediaChannelName,
          androidNotificationOngoing: false,
          androidStopForegroundOnPause: false,
        ),
      );
    } finally {
      _starting = false;
    }
    await _platform.claimMediaButtons();
  }

  bool _wasPlaying = false;

  @override
  void publish(Session session, Duration position) {
    final data = session.data;
    final handler = _handler;
    if (data == null || handler == null) return;
    handler.publish(data, position);
    final playing = data.playback.playing;
    // Another media app can take the button session: claim it again when
    // playback starts on the desktop.
    if (playing && !_wasPlaying) unawaited(_platform.claimMediaButtons());
    _wasPlaying = playing;
  }

  @override
  Future<void> stop() async {
    _actions = null;
    _wasPlaying = false;
    await _handler?.stop();
  }
}

/// Late-bound [MediaActions]: the handler lives as long as the process, the
/// connection comes and goes.
class _Forward implements MediaActions {
  _Forward(this._get);
  final MediaActions? Function() _get;

  @override
  Future<void> play() async => _get()?.play();
  @override
  Future<void> pause() async => _get()?.pause();
  @override
  Future<void> next() async => _get()?.next();
  @override
  Future<void> previous() async => _get()?.previous();
  @override
  Future<void> seek(Duration position) async => _get()?.seek(position);
  @override
  Future<void> setVolume(int volume) async => _get()?.setVolume(volume);
}

class _ApiActions implements MediaActions {
  _ApiActions(this._ref);
  final Ref _ref;

  @override
  Future<void> play() async => _ref.read(apiProvider)?.play();
  @override
  Future<void> pause() async => _ref.read(apiProvider)?.pause();
  @override
  Future<void> next() async => _ref.read(apiProvider)?.next();
  @override
  Future<void> previous() async => _ref.read(apiProvider)?.previous();
  @override
  Future<void> seek(Duration position) async =>
      _ref.read(apiProvider)?.seek(position.inMilliseconds);
  @override
  Future<void> setVolume(int volume) async =>
      _ref.read(apiProvider)?.setVolume(volume);
}

final mediaPlatformProvider = Provider<MediaPlatform>(
  (ref) => MethodChannelMediaPlatform(),
);
final mediaSessionProvider = Provider<MediaSession>(
  (ref) => AudioServiceMediaSession(ref.watch(mediaPlatformProvider)),
);

/// How long the desktop may be unreachable before the notification goes.
const mediaOfflineGrace = Duration(seconds: 30);

/// Keeps the media session in step with the connection: it runs (as a
/// foreground service) while connected, mirrors the desktop's state, and
/// ends shortly after the link is gone.
final mediaBridgeProvider = Provider<void>((ref) {
  final media = ref.watch(mediaSessionProvider);
  final actions = _ApiActions(ref);
  var running = false;
  Timer? grace;

  void publish() {
    final session = ref.read(sessionProvider);
    final data = session.data;
    if (data == null) return;
    final position = interpolatePosition(
      data.playback.position,
      localNowMs: ref.read(nowMsProvider)(),
      clockOffsetMs: ref.read(clockSyncProvider).offsetMs,
      durationMs: data.track?.durationMs ?? data.playback.durationMs,
    );
    media.publish(session, Duration(milliseconds: position));
  }

  Future<void> shutDown() async {
    grace?.cancel();
    grace = null;
    if (running) {
      running = false;
      await media.stop();
    }
  }

  void onSession(Session? previous, Session next) {
    switch (next.status) {
      case LinkStatus.connected:
        grace?.cancel();
        grace = null;
        if (!running && next.data != null) {
          running = true;
          unawaited(
            media.start(actions).then((_) {
              publish();
            }),
          );
        } else if (running) {
          publish();
        }
      case LinkStatus.connecting:
      case LinkStatus.offline:
        if (running && grace == null) {
          grace = Timer(mediaOfflineGrace, () => unawaited(shutDown()));
        }
      case LinkStatus.none:
      case LinkStatus.revoked:
        unawaited(shutDown());
    }
  }

  ref.listen<Session>(sessionProvider, onSession, fireImmediately: true);
  ref.onDispose(() {
    grace?.cancel();
  });
});
