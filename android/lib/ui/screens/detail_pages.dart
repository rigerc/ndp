import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../core/format.dart';
import '../../data/remote/remote_api.dart';
import '../../data/remote/rules.dart';
import '../../l10n/app_localizations.dart';
import '../../state/library_providers.dart';
import '../theme.dart';
import '../widgets/commands.dart';
import '../widgets/cover_art.dart';
import '../widgets/library_widgets.dart';

class _DetailScaffold extends StatelessWidget {
  const _DetailScaffold({required this.title, required this.children});
  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(title, maxLines: 1, overflow: TextOverflow.ellipsis),
      ),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
        children: children,
      ),
    );
  }
}

/// Plays or queues [source] on the desktop and says so.
class _QueueButtons extends ConsumerWidget {
  const _QueueButtons({required this.source});
  final QueueSource source;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    return QueueActions(
      onPlay: () => sendCommand(
        context,
        ref,
        (api) => api.replaceQueue(source),
        done: l.startedOnDesktop,
      ),
      onPlayNext: () => sendCommand(
        context,
        ref,
        (api) => api.addToQueue(source, next: true),
        done: l.willPlayNext,
      ),
      onAdd: () => sendCommand(
        context,
        ref,
        (api) => api.addToQueue(source, next: false),
        done: l.addedToQueue,
      ),
    );
  }
}

class AlbumDetailPage extends ConsumerWidget {
  const AlbumDetailPage({super.key, required this.id});
  final String id;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final detail = ref.watch(albumDetailProvider(id));
    return _DetailScaffold(
      title: detail.value?.album.name ?? '',
      children: [
        asyncView(
          context,
          detail,
          onRetry: () => ref.invalidate(albumDetailProvider(id)),
          (d) {
            final album = d.album;
            final facts = [
              if (album.year != null) '${album.year}',
              l.songCount(album.songCount),
              formatMs(album.durationMs),
            ].join(' · ');
            return Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Center(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 260),
                    child: CoverArt(
                      coverId: album.coverId,
                      seed: album.name,
                      size: 600,
                    ),
                  ),
                ),
                const SizedBox(height: 14),
                Text(
                  album.name,
                  style: const TextStyle(
                    fontSize: 24,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                if (album.artist != null)
                  TextButton(
                    key: const ValueKey('album-artist'),
                    style: TextButton.styleFrom(
                      padding: EdgeInsets.zero,
                      alignment: Alignment.centerLeft,
                    ),
                    onPressed: album.artistId == null
                        ? null
                        : () => context.push(
                            '/library/artist/${Uri.encodeComponent(album.artistId!)}',
                          ),
                    child: Text(album.artist!),
                  ),
                Text(
                  facts,
                  style: const TextStyle(color: SegueColors.darkMuted),
                ),
                const SizedBox(height: 12),
                _QueueButtons(source: AlbumSource(album.id)),
                const SizedBox(height: 10),
                for (var i = 0; i < d.songs.length; i++)
                  SongTile(
                    song: d.songs[i],
                    showArtist: false,
                    onTap: () => sendCommand(
                      context,
                      ref,
                      (api) => api.replaceQueue(
                        AlbumSource(album.id),
                        startIndex: i,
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

class ArtistDetailPage extends ConsumerWidget {
  const ArtistDetailPage({super.key, required this.id});
  final String id;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final detail = ref.watch(artistDetailProvider(id));
    return _DetailScaffold(
      title: detail.value?.artist.name ?? '',
      children: [
        asyncView(
          context,
          detail,
          onRetry: () => ref.invalidate(artistDetailProvider(id)),
          (d) => Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                d.artist.name,
                style: const TextStyle(
                  fontSize: 24,
                  fontWeight: FontWeight.w600,
                ),
              ),
              Text(
                '${l.albumCount(d.artist.albumCount)} · ${l.songCount(d.artist.songCount)}',
                style: const TextStyle(color: SegueColors.darkMuted),
              ),
              const SizedBox(height: 12),
              _QueueButtons(source: ArtistSource(d.artist.id)),
              SectionTitle(l.tabAlbums),
              AlbumGrid(
                albums: d.albums,
                onOpen: (a) =>
                    context.push('/library/album/${Uri.encodeComponent(a.id)}'),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class PlaylistDetailPage extends ConsumerWidget {
  const PlaylistDetailPage({super.key, required this.id});
  final String id;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final detail = ref.watch(playlistDetailProvider(id));
    return _DetailScaffold(
      title: detail.value?.playlist.name ?? '',
      children: [
        asyncView(
          context,
          detail,
          onRetry: () => ref.invalidate(playlistDetailProvider(id)),
          (d) => Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                d.playlist.name,
                style: const TextStyle(
                  fontSize: 24,
                  fontWeight: FontWeight.w600,
                ),
              ),
              Text(
                [
                  if (d.smart) l.smartPlaylist,
                  l.songCount(d.playlist.songCount),
                  formatMs(d.playlist.durationMs),
                ].join(' · '),
                style: const TextStyle(color: SegueColors.darkMuted),
              ),
              const SizedBox(height: 12),
              _QueueButtons(
                source: PlaylistSource(d.playlist.id, smart: d.smart),
              ),
              if (d.smart) ...[
                SectionTitle(l.rules),
                RulesView(rules: d.rules),
              ],
              SectionTitle(l.songs),
              for (var i = 0; i < d.songs.length; i++)
                SongTile(
                  song: d.songs[i],
                  onTap: () => sendCommand(
                    context,
                    ref,
                    (api) => api.replaceQueue(
                      PlaylistSource(d.playlist.id, smart: d.smart),
                      startIndex: i,
                    ),
                  ),
                ),
            ],
          ),
        ),
      ],
    );
  }
}

/// A read-only view of a smart playlist's rules: one row per condition,
/// nested groups indented.
class RulesView extends StatelessWidget {
  const RulesView({super.key, required this.rules});
  final Object? rules;

  static String operatorLabel(AppLocalizations l, String operator) =>
      switch (operator) {
        'is' => l.opIs,
        'isNot' => l.opIsNot,
        'gt' => l.opGt,
        'lt' => l.opLt,
        'contains' => l.opContains,
        'notContains' => l.opNotContains,
        'startsWith' => l.opStartsWith,
        'endsWith' => l.opEndsWith,
        'inTheRange' => l.opInTheRange,
        'before' => l.opBefore,
        'after' => l.opAfter,
        'inTheLast' => l.opInTheLast,
        'notInTheLast' => l.opNotInTheLast,
        'inPlaylist' => l.opInPlaylist,
        'notInPlaylist' => l.opNotInPlaylist,
        _ => operator,
      };

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final rows = ruleRows(rules);
    if (rows.isEmpty) {
      return Text(
        l.noRules,
        style: const TextStyle(color: SegueColors.darkMuted),
      );
    }
    return Column(
      key: const ValueKey('rules-view'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        for (final row in rows)
          Padding(
            padding: EdgeInsets.only(left: 16.0 * row.depth, top: 4, bottom: 4),
            child: switch (row) {
              RuleGroup(:final matchAll) => Text(
                matchAll ? l.matchAll : l.matchAny,
                style: const TextStyle(
                  fontWeight: FontWeight.w600,
                  color: SegueColors.actionDark,
                ),
              ),
              RuleCondition(:final field, :final operator, :final value) =>
                Text(
                  [
                    field,
                    if (operator.isNotEmpty) operatorLabel(l, operator),
                    value,
                  ].join(' '),
                ),
              RuleOption(:final name, :final value) => Text(
                '${_optionLabel(l, name)}: $value',
                style: const TextStyle(color: SegueColors.darkMuted),
              ),
            },
          ),
      ],
    );
  }

  static String _optionLabel(AppLocalizations l, String name) => switch (name) {
    'sort' => l.ruleSort,
    'order' => l.ruleOrder,
    'limit' => l.ruleLimit,
    'offset' => l.ruleOffset,
    _ => name,
  };
}
