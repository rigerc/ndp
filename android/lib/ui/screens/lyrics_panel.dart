import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../data/remote/position.dart';
import '../../l10n/app_localizations.dart';
import '../../state/library_providers.dart';
import '../../state/session.dart';
import '../theme.dart';

/// Lyrics of the current song. Synced lines highlight the one being sung.
class LyricsPanel extends ConsumerStatefulWidget {
  const LyricsPanel({super.key, required this.songId});
  final String songId;

  @override
  ConsumerState<LyricsPanel> createState() => _LyricsPanelState();
}

class _LyricsPanelState extends ConsumerState<LyricsPanel> {
  Timer? _timer;
  int _nowMs = 0;
  int _activeShown = -1;
  final _keys = <int, GlobalKey>{};

  @override
  void initState() {
    super.initState();
    _nowMs = ref.read(nowMsProvider)();
    _timer = Timer.periodic(const Duration(milliseconds: 250), (_) {
      if (mounted) setState(() => _nowMs = ref.read(nowMsProvider)());
    });
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final lyrics = ref.watch(lyricsProvider(widget.songId));
    final playback = ref.watch(sessionProvider.select((s) => s.data?.playback));
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          l.lyrics,
          style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 7),
        lyrics.when(
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (_, _) => Text(l.noLyrics),
          data: (value) {
            if (value == null || value.lines.isEmpty) {
              return Text(
                l.noLyrics,
                style: const TextStyle(color: SegueColors.darkMuted),
              );
            }
            var active = -1;
            if (value.synced && playback != null) {
              final position = interpolatePosition(
                playback.position,
                localNowMs: _nowMs,
                clockOffsetMs: ref.read(clockSyncProvider).offsetMs,
              );
              for (var i = 0; i < value.lines.length; i++) {
                final start = value.lines[i].startMs;
                if (start != null && start <= position) active = i;
              }
            }
            if (active != _activeShown) {
              _activeShown = active;
              WidgetsBinding.instance.addPostFrameCallback((_) {
                final ctx = _keys[active]?.currentContext;
                if (ctx != null && ctx.mounted) {
                  Scrollable.ensureVisible(
                    ctx,
                    alignment: .4,
                    duration: const Duration(milliseconds: 250),
                  );
                }
              });
            }
            return Column(
              key: const ValueKey('lyrics-lines'),
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                for (var i = 0; i < value.lines.length; i++)
                  Padding(
                    key: _keys.putIfAbsent(i, GlobalKey.new),
                    padding: const EdgeInsets.symmetric(vertical: 4),
                    child: Text(
                      value.lines[i].text.isEmpty ? ' ' : value.lines[i].text,
                      style: TextStyle(
                        fontSize: i == active ? 18 : 15,
                        fontWeight: i == active
                            ? FontWeight.w700
                            : FontWeight.w400,
                        color: i == active
                            ? SegueColors.actionDark
                            : SegueColors.darkMuted,
                      ),
                    ),
                  ),
              ],
            );
          },
        ),
      ],
    );
  }
}
