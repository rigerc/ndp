# Android media session for a remote player

Decided on 3 Dec 2026 by the package 4.7 spike. It settles the open question in the plan: `audio_service` or native Kotlin for the media session.

## Context

The Android app plays no audio. It controls the desktop over the LAN, so the phone must show a media notification and lock-screen controls, react to Bluetooth and headset buttons, and send the hardware volume keys to the desktop instead of the phone's music stream. All of it must keep working while the app is in the background.

## What we tried

We built a throwaway Flutter app (Flutter 3.47.5) with `audio_service` 0.18.19, the newest release on pub.dev. It has no `just_audio` and no ExoPlayer. A Dart `BaseAudioHandler` fakes a remote: a timer advances the position of a three-track list, every handler call logs a `SPIKE HANDLER ...` line, and a 0 to 100 volume is published through `RemoteAndroidPlaybackInfo` (absolute control, max 100).

We ran it on the API 35 emulator (`feishin_mvp_api35`, headless). No Android 10 image is installed, so API 29 is untested. We did not download one.

We tried two variants:

1. **Plain `audio_service`.** The handler only.
2. **`audio_service` plus a silent local audio track.** About 15 lines of Kotlin start an `AudioTrack` that writes zeros, started through a method channel when the remote starts playing.

We did not need the Kotlin `MediaSessionService` fallback in the plan. `audio_service` already builds its `MediaSessionCompat` with a `VolumeProviderCompat` when it receives `RemoteAndroidPlaybackInfo`, so remote volume works as it is.

## Evidence

The app was in the background (Home pressed) for every check unless noted. Logs came from `adb logcat -d -s flutter`.

1. **Notification and lock screen.** The notification shade (`adb shell cmd statusbar expand-notifications`) and the lock screen (a PIN was set, the screen slept and woke) both show the media card with "Song B / Fake Artist", a progress bar, previous, pause or play, and next. Tapping each control produced `HANDLER next`, `previous`, `pause`, `play`, and tapping the progress bar produced `HANDLER seek 106s`. This needs nothing beyond the handler.
2. **Media buttons.**
   - Plain `audio_service` fails here. `adb shell input keyevent KEYCODE_MEDIA_PLAY_PAUSE`, `KEYCODE_MEDIA_NEXT`, `KEYCODE_MEDIA_PREVIOUS` and `adb shell cmd media_session dispatch play-pause|next` reached no handler. `dumpsys media_session` showed `Media button session is null` and `Last MediaButtonReceiver: null`, even though the session was active and playing. Android routes media keys to the app that last played local audio, and a remote player never does.
   - With the silent `AudioTrack`, `dumpsys media_session` reported `Media button session is dev.spike.media_spike/media-session/N`, and every key event above logged the matching handler call (`play`, `pause`, `next`, `previous`). This held while the track was running and also after we stopped it four seconds later, so a short silent clip when the remote connects or starts playing is enough. Keys still worked on the lock screen.
3. **Volume keys.** `dumpsys media_session` shows `volumeType=REMOTE, controlType=ABSOLUTE, max=100, current=40` for our session. With the app in the background, `adb shell input keyevent KEYCODE_VOLUME_UP` logged `HANDLER adjustRemoteVolume 1` and `KEYCODE_VOLUME_DOWN` logged `adjustRemoteVolume -1`. The handler republished the new level and `current` followed (40, then 45 after +5 +5 -5). A direction of 0 follows each adjustment and must be ignored. The same worked on the lock screen, with and without the silent track. Volume does not depend on the media button session.
4. **No local playback, background, foreground service.** Variant 1 plays nothing at all, and the media card, the remote volume and the seek bar worked. `dumpsys activity services` showed `AudioService` with `isForeground=true`, `types=0x00000002` (mediaPlayback), and a `category=transport` notification flagged `NO_CLEAR|FOREGROUND_SERVICE`. The app kept answering while in the background. We did not test swiping the app out of recents or Doze.

## Decision

Use `audio_service` for the media session in package 4.8, with no Kotlin `MediaSessionService`. Add one small native piece: a silent `AudioTrack` that claims the media button session when the remote connects. This is the only way we found to make Bluetooth and headset buttons reach a player that produces no local audio.

Why not the Kotlin fallback: it would need the same silent-audio trick for media keys, and it would add a `MediaSessionService`, a notification builder and a bridge for something `audio_service` already does.

## Packages to pin

- `audio_service: 0.18.19` (pulls in `audio_session` 0.2.4 and `rxdart` 0.28.0).
- Flutter 3.47.5 from `android/.fvmrc`.
- Keep `android/app` on `minSdk` from Flutter's default. The spike built and ran with the defaults.

## Code pattern for 4.8

Dart. The handler is a thin mirror of the desktop state. It never decides anything: it forwards each call to the desktop and republishes what the desktop reports.

```dart
class RemoteHandler extends BaseAudioHandler with SeekHandler {
  RemoteHandler(this._desktop);
  final DesktopClient _desktop;

  // Call when the desktop state changes (WebSocket event).
  void publish(DesktopState s) {
    mediaItem.add(MediaItem(
        id: s.trackId, title: s.title, artist: s.artist, duration: s.duration));
    playbackState.add(PlaybackState(
      controls: [MediaControl.skipToPrevious,
          s.playing ? MediaControl.pause : MediaControl.play,
          MediaControl.skipToNext],
      systemActions: const {MediaAction.seek},
      androidCompactActionIndices: const [0, 1, 2],
      processingState: AudioProcessingState.ready,
      playing: s.playing,
      updatePosition: s.position,
      speed: s.playing ? 1.0 : 0.0,
    ));
    androidPlaybackInfo.add(RemoteAndroidPlaybackInfo(
        volumeControlType: AndroidVolumeControlType.absolute,
        maxVolume: 100, volume: s.volume));
  }

  @override Future<void> play() => _desktop.play();
  @override Future<void> pause() => _desktop.pause();
  @override Future<void> skipToNext() => _desktop.next();
  @override Future<void> skipToPrevious() => _desktop.previous();
  @override Future<void> seek(Duration p) => _desktop.seek(p);
  @override Future<void> androidSetRemoteVolume(int v) => _desktop.setVolume(v);
  @override Future<void> androidAdjustRemoteVolume(AndroidVolumeDirection d) async {
    if (d.index == 0) return; // "same" follows every adjustment
    await _desktop.setVolume((volume + d.index * 5).clamp(0, 100));
  }
}
```

Start the service only while connected: call `AudioService.init(builder: ..., config: AudioServiceConfig(androidNotificationChannelId: ..., androidNotificationChannelName: ..., androidNotificationOngoing: false, androidStopForegroundOnPause: false))` when the connection comes up, and `handler.stop()` when it is dropped or the user disconnects. `androidStopForegroundOnPause: false` keeps the service in the foreground while paused so the media card does not vanish.

Kotlin. `MainActivity` extends `AudioServiceActivity` and exposes a method channel. Call `claimMediaButtons` when the remote connects and again when the user presses play in the app, since another media app can take the button session.

```kotlin
class MainActivity : AudioServiceActivity() {
  override fun configureFlutterEngine(engine: FlutterEngine) {
    super.configureFlutterEngine(engine)
    MethodChannel(engine.dartExecutor.binaryMessenger, "segue/media").setMethodCallHandler { c, r ->
      if (c.method == "claimMediaButtons") { playSilence(); r.success(null) } else r.notImplemented()
    }
  }
  private fun playSilence() {
    val t = AudioTrack.Builder()
      .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA)
        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
      .setAudioFormat(AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT)
        .setSampleRate(8000).setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build())
      .setBufferSizeInBytes(8000).setTransferMode(AudioTrack.MODE_STREAM).build()
    t.play()
    Thread { repeat(5) { t.write(ByteArray(1600), 0, 1600) }; t.stop(); t.release() }.start()
  }
}
```

The spike held the track for about four seconds and released it. 4.8 should write roughly one second of zeros. Do not request audio focus: the track is silent and must not interrupt other apps.

## Manifest entries

These are what the spike used. Declare them in `android/app/src/main/AndroidManifest.xml`.

```xml
<uses-permission android:name="android.permission.INTERNET"/>
<uses-permission android:name="android.permission.WAKE_LOCK"/>
<uses-permission android:name="android.permission.FOREGROUND_SERVICE"/>
<uses-permission android:name="android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK"/>
<uses-permission android:name="android.permission.POST_NOTIFICATIONS"/>

<activity android:name=".MainActivity" ... />   <!-- extends AudioServiceActivity -->

<service android:name="com.ryanheise.audioservice.AudioService"
    android:foregroundServiceType="mediaPlayback" android:exported="true">
  <intent-filter><action android:name="android.media.browse.MediaBrowserService"/></intent-filter>
</service>
<receiver android:name="com.ryanheise.audioservice.MediaButtonReceiver" android:exported="true">
  <intent-filter><action android:name="android.intent.action.MEDIA_BUTTON"/></intent-filter>
</receiver>
```

`POST_NOTIFICATIONS` is a runtime permission on Android 13 and newer, and the spike installed with `-g`, so the first-run prompt was not exercised. Ask for it before starting the service. `audio_service` hardcodes the `mediaPlayback` service type, so `connectedDevice` is not an option without patching the plugin, and `mediaPlayback` worked on API 35 with no extra permission.

## Known gaps

- **API 29 is untested.** No Android 10 image is installed. Android 10 predates the newer media-key routing and the media controls card, so 4.8 must repeat checks 1 to 3 there. The plan wants Android 10 and 15 covered; we covered only API 35.
- **Media buttons rely on a silent audio workaround.** It is tested on one emulator build. Real Bluetooth hardware, a car head unit and other vendors' media-key routing are untested. If another app plays audio later, it takes the button session and the keys stop reaching us until we claim it again.
- Swiping the app away, Doze, battery optimisation and a service restart after the process is killed are untested. In the spike the activity-owned track was the only thing tied to the activity, and the foreground service held the process.
- Volume steps are our choice (5 per key press); a real implementation should match the desktop's step and debounce. Android also shows the system volume panel for the remote session, and we did not check its look.
- The spike never ran against a real desktop, so connection loss, `since` reconnects and ending the session on disconnect are 4.8 work.
