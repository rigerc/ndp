import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../../state/session.dart';
import '../theme.dart';
import 'cover_art.dart';

/// The small player above the nav bar on the Library tab.
class MiniPlayer extends ConsumerWidget {
  const MiniPlayer({super.key, required this.onOpen});

  final VoidCallback onOpen;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider);
    final data = session.data;
    final track = data?.track;
    if (track == null || data == null) return const SizedBox.shrink();
    final playing = data.playback.playing;
    return Material(
      color: SegueColors.surfaceRaised,
      child: Container(
        decoration: const BoxDecoration(
          border: Border(top: BorderSide(color: SegueColors.line)),
        ),
        padding: const EdgeInsets.fromLTRB(12, 6, 4, 6),
        child: Row(
          children: [
            Expanded(
              child: InkWell(
                key: const ValueKey('mini-player-open'),
                onTap: onOpen,
                child: ConstrainedBox(
                  constraints: const BoxConstraints(minHeight: 44),
                  child: Row(
                    children: [
                      CoverArt(
                        coverId: data.nowPlaying.coverId ?? track.coverId,
                        seed: track.title,
                        size: 96,
                        radius: 4,
                        dimension: 35,
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              track.title,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(
                                fontWeight: FontWeight.w600,
                                fontSize: 13,
                              ),
                            ),
                            Text(
                              l.onDesktop(session.desktop?.name ?? ''),
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(
                                fontSize: 11,
                                color: SegueColors.darkMuted,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            IconButton(
              key: const ValueKey('mini-player-toggle'),
              tooltip: playing ? l.pause : l.play,
              onPressed: () {
                final api = session.api;
                if (api == null) return;
                playing ? api.pause() : api.play();
              },
              icon: Icon(playing ? Icons.pause : Icons.play_arrow),
              style: IconButton.styleFrom(minimumSize: const Size(44, 44)),
            ),
          ],
        ),
      ),
    );
  }
}
