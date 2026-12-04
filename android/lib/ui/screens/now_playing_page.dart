import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../data/remote/events.dart';
import '../../l10n/app_localizations.dart';
import '../../state/session.dart';
import '../theme.dart';
import '../widgets/commands.dart';
import '../widgets/cover_art.dart';
import '../widgets/empty_state.dart';
import '../widgets/transport_controls.dart';
import '../widgets/wave_seek_bar.dart';
import 'lyrics_panel.dart';
import 'queue_panel.dart';

enum _Panel { queue, lyrics }

class NowPlayingPage extends ConsumerStatefulWidget {
  const NowPlayingPage({super.key});

  @override
  ConsumerState<NowPlayingPage> createState() => _NowPlayingPageState();
}

class _NowPlayingPageState extends ConsumerState<NowPlayingPage> {
  _Panel? _panel;

  @override
  Widget build(BuildContext context) {
    return ConnectionGate(
      builder: (context) {
        final data = ref.watch(sessionProvider.select((s) => s.data));
        if (data == null) {
          return const Center(child: CircularProgressIndicator());
        }
        return _content(context, data);
      },
    );
  }

  Widget _content(BuildContext context, DesktopState data) {
    final l = AppLocalizations.of(context);
    final track = data.track;
    final playback = data.playback;
    if (track == null) {
      return Center(
        child: Text(
          l.nothingPlaying,
          style: const TextStyle(color: SegueColors.darkMuted),
        ),
      );
    }
    final durationMs = track.durationMs ?? playback.durationMs ?? 0;
    final subtitle = [
      if (track.artist != null) track.artist!,
      if (track.album != null) track.album!,
    ].join(' · ');
    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 15, 16, 18),
      children: [
        Center(
          child: ConstrainedBox(
            constraints: BoxConstraints(
              maxWidth: 340,
              maxHeight: MediaQuery.sizeOf(context).height * .42,
            ),
            child: CoverArt(
              key: const ValueKey('now-playing-cover'),
              coverId: data.nowPlaying.coverId ?? track.coverId,
              seed: track.title,
              size: 600,
            ),
          ),
        ),
        const SizedBox(height: 15),
        Row(
          children: [
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    track.title,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(
                      fontSize: 28,
                      fontWeight: FontWeight.w600,
                      height: 1.12,
                      letterSpacing: -1,
                    ),
                  ),
                  if (subtitle.isNotEmpty)
                    Padding(
                      padding: const EdgeInsets.only(top: 4),
                      child: Text(
                        subtitle,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(
                          fontSize: 12,
                          color: SegueColors.darkMuted,
                        ),
                      ),
                    ),
                ],
              ),
            ),
            IconButton(
              key: const ValueKey('love'),
              tooltip: track.loved ? l.unloveTrack : l.loveTrack,
              isSelected: track.loved,
              icon: const Icon(Icons.favorite_border),
              selectedIcon: const Icon(Icons.favorite),
              color: SegueColors.darkMuted,
              style: IconButton.styleFrom(
                minimumSize: const Size(48, 48),
                foregroundColor: track.loved ? SegueColors.actionDark : null,
              ),
              onPressed: () {
                final loved = !track.loved;
                ref.read(sessionProvider.notifier).markLoved(track.id, loved);
                sendCommand(context, ref, (api) => api.love(track.id, loved));
              },
            ),
          ],
        ),
        const SizedBox(height: 10),
        WaveSeekBar(
          key: ValueKey('wave-${track.id}'),
          songId: track.id,
          durationMs: durationMs,
          anchor: playback.position,
          onSeek: (ms) => sendCommand(context, ref, (api) => api.seek(ms)),
        ),
        const SizedBox(height: 11),
        TransportControls(
          playing: playback.playing,
          shuffle: playback.shuffle,
          repeat: playback.repeat,
          onShuffle: () => sendCommand(
            context,
            ref,
            (api) => api.setMode(shuffle: !playback.shuffle),
          ),
          onPrevious: () => sendCommand(context, ref, (api) => api.previous()),
          onPlayPause: () => sendCommand(
            context,
            ref,
            (api) => playback.playing ? api.pause() : api.play(),
          ),
          onNext: () => sendCommand(context, ref, (api) => api.next()),
          onRepeat: () => sendCommand(
            context,
            ref,
            (api) => api.setMode(repeat: _nextRepeat(playback.repeat)),
          ),
        ),
        const SizedBox(height: 10),
        _VolumeRow(volume: playback.volume),
        const SizedBox(height: 6),
        Row(
          children: [
            Expanded(
              child: _PanelButton(
                key: const ValueKey('panel-queue'),
                label: l.queue,
                selected: _panel == _Panel.queue,
                onPressed: () => setState(
                  () => _panel = _panel == _Panel.queue ? null : _Panel.queue,
                ),
              ),
            ),
            const SizedBox(width: 8),
            Expanded(
              child: _PanelButton(
                key: const ValueKey('panel-lyrics'),
                label: l.lyrics,
                selected: _panel == _Panel.lyrics,
                onPressed: () => setState(
                  () => _panel = _panel == _Panel.lyrics ? null : _Panel.lyrics,
                ),
              ),
            ),
          ],
        ),
        if (_panel != null) ...[
          const SizedBox(height: 13),
          const Divider(),
          const SizedBox(height: 10),
          if (_panel == _Panel.queue)
            const QueuePanel()
          else
            LyricsPanel(songId: track.id),
        ],
      ],
    );
  }

  static String _nextRepeat(String current) => switch (current) {
    'off' => 'all',
    'all' => 'one',
    _ => 'off',
  };
}

class _PanelButton extends StatelessWidget {
  const _PanelButton({
    super.key,
    required this.label,
    required this.selected,
    required this.onPressed,
  });

  final String label;
  final bool selected;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      selected: selected,
      button: true,
      child: OutlinedButton(
        onPressed: onPressed,
        style: OutlinedButton.styleFrom(
          backgroundColor: selected ? const Color(0xFF2B2358) : null,
          side: BorderSide(
            color: selected ? SegueColors.actionDark : SegueColors.controlLine,
          ),
        ),
        child: Text(label),
      ),
    );
  }
}

/// The desktop's volume. Follows the desktop while untouched; while the
/// thumb is down it shows the finger and sends the value, at most every
/// 120 ms and once more when released.
class _VolumeRow extends ConsumerStatefulWidget {
  const _VolumeRow({required this.volume});
  final int volume;

  @override
  ConsumerState<_VolumeRow> createState() => _VolumeRowState();
}

class _VolumeRowState extends ConsumerState<_VolumeRow> {
  double? _dragging;
  DateTime _lastSent = DateTime.fromMillisecondsSinceEpoch(0);

  void _send(double value) {
    sendCommand(context, ref, (api) => api.setVolume(value.round()));
    _lastSent = DateTime.now();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final value = _dragging ?? widget.volume.toDouble();
    return Container(
      constraints: const BoxConstraints(minHeight: 44),
      decoration: const BoxDecoration(
        border: Border(top: BorderSide(color: SegueColors.line)),
      ),
      child: Row(
        children: [
          Text(
            l.desktopVolume,
            style: const TextStyle(fontSize: 12, color: SegueColors.darkMuted),
          ),
          const Spacer(),
          SizedBox(
            width: 180,
            child: Slider(
              key: const ValueKey('volume'),
              semanticFormatterCallback: (v) => '${v.round()}%',
              value: value.clamp(0, 100),
              min: 0,
              max: 100,
              onChanged: (v) {
                setState(() => _dragging = v);
                if (DateTime.now().difference(_lastSent) >
                    const Duration(milliseconds: 120)) {
                  _send(v);
                }
              },
              onChangeEnd: (v) {
                _send(v);
                setState(() => _dragging = null);
              },
            ),
          ),
        ],
      ),
    );
  }
}
