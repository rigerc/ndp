import 'package:audio_service/audio_service.dart';

import '../data/remote/events.dart';

/// What the system media controls ask of the desktop.
abstract class MediaActions {
  Future<void> play();
  Future<void> pause();
  Future<void> next();
  Future<void> previous();
  Future<void> seek(Duration position);
  Future<void> setVolume(int volume);
}

/// Volume change per hardware key press, on the desktop's 0 to 100 scale.
const volumeKeyStep = 5;

/// The media session of the remote. It plays nothing: it mirrors the
/// desktop's state for the notification, lock screen, Bluetooth buttons and
/// volume keys, and forwards every command to the desktop. See
/// `docs/decisions/android-media-session.md`.
class RemoteHandler extends BaseAudioHandler with SeekHandler {
  RemoteHandler(this._actions);

  final MediaActions _actions;
  int _volume = 100;

  /// Publishes the desktop's state. [position] is the position now.
  void publish(DesktopState state, Duration position, {Uri? artUri}) {
    final track = state.track;
    final playing = state.playback.playing;
    if (track == null) {
      mediaItem.add(null);
    } else {
      mediaItem.add(
        MediaItem(
          id: track.id,
          title: track.title,
          artist: track.artist,
          album: track.album,
          duration: track.durationMs == null
              ? null
              : Duration(milliseconds: track.durationMs!),
          artUri: artUri,
        ),
      );
    }
    playbackState.add(
      PlaybackState(
        controls: [
          MediaControl.skipToPrevious,
          if (playing) MediaControl.pause else MediaControl.play,
          MediaControl.skipToNext,
        ],
        systemActions: const {MediaAction.seek},
        androidCompactActionIndices: const [0, 1, 2],
        processingState: track == null
            ? AudioProcessingState.idle
            : state.playback.buffering
            ? AudioProcessingState.buffering
            : AudioProcessingState.ready,
        playing: playing,
        updatePosition: position,
        speed: playing ? 1.0 : 0.0,
      ),
    );
    _volume = state.playback.volume;
    androidPlaybackInfo.add(
      RemoteAndroidPlaybackInfo(
        volumeControlType: AndroidVolumeControlType.absolute,
        maxVolume: 100,
        volume: _volume,
      ),
    );
  }

  @override
  Future<void> play() => _actions.play();

  @override
  Future<void> pause() => _actions.pause();

  @override
  Future<void> skipToNext() => _actions.next();

  @override
  Future<void> skipToPrevious() => _actions.previous();

  @override
  Future<void> seek(Duration position) => _actions.seek(position);

  @override
  Future<void> androidSetRemoteVolume(int volumeIndex) =>
      _actions.setVolume(volumeIndex.clamp(0, 100));

  @override
  Future<void> androidAdjustRemoteVolume(
    AndroidVolumeDirection direction,
  ) async {
    // "same" follows every adjustment and must be ignored.
    if (direction.index == 0) return;
    final next = (_volume + direction.index * volumeKeyStep).clamp(0, 100);
    _volume = next;
    await _actions.setVolume(next);
  }

  /// Ends the session: the notification goes and the service stops.
  @override
  Future<void> stop() async {
    mediaItem.add(null);
    playbackState.add(
      PlaybackState(processingState: AudioProcessingState.idle, playing: false),
    );
    await super.stop();
  }
}
