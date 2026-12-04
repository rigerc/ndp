import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../data/remote/remote_api.dart';
import '../../l10n/app_localizations.dart';
import '../../core/format.dart';
import '../theme.dart';
import 'cover_art.dart';

/// A square album card: cover, name, artist.
class AlbumCard extends StatelessWidget {
  const AlbumCard({super.key, required this.album, required this.onTap});
  final AlbumInfo album;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      borderRadius: BorderRadius.circular(6),
      onTap: onTap,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          CoverArt(
            coverId: album.coverId,
            seed: album.name,
            size: 300,
            radius: 5,
          ),
          const SizedBox(height: 6),
          Text(
            album.name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600),
          ),
          if (album.artist != null)
            Text(
              album.artist!,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(
                fontSize: 11,
                color: SegueColors.darkMuted,
              ),
            ),
        ],
      ),
    );
  }
}

class AlbumGrid extends StatelessWidget {
  const AlbumGrid({super.key, required this.albums, required this.onOpen});
  final List<AlbumInfo> albums;
  final void Function(AlbumInfo album) onOpen;

  @override
  Widget build(BuildContext context) {
    return GridView.builder(
      shrinkWrap: true,
      physics: const NeverScrollableScrollPhysics(),
      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
        crossAxisCount: 3,
        mainAxisSpacing: 12,
        crossAxisSpacing: 8,
        childAspectRatio: .74,
      ),
      itemCount: albums.length,
      itemBuilder: (context, i) =>
          AlbumCard(album: albums[i], onTap: () => onOpen(albums[i])),
    );
  }
}

/// A list row: leading widget, title, subtitle, chevron.
class NavRow extends StatelessWidget {
  const NavRow({
    super.key,
    required this.leading,
    required this.title,
    this.subtitle,
    required this.onTap,
    this.trailing,
  });

  final Widget leading;
  final String title;
  final String? subtitle;
  final VoidCallback onTap;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      borderRadius: BorderRadius.circular(8),
      onTap: onTap,
      child: ConstrainedBox(
        constraints: const BoxConstraints(minHeight: 52),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 3, horizontal: 2),
          child: Row(
            children: [
              leading,
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(
                        fontSize: 14,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                    if (subtitle != null)
                      Text(
                        subtitle!,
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
              trailing ??
                  const Icon(
                    Icons.chevron_right,
                    size: 18,
                    color: SegueColors.darkMuted,
                  ),
            ],
          ),
        ),
      ),
    );
  }
}

class SectionTitle extends StatelessWidget {
  const SectionTitle(this.text, {super.key});
  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(top: 16, bottom: 7),
    child: Text(
      text,
      style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600),
    ),
  );
}

class SongTile extends StatelessWidget {
  const SongTile({
    super.key,
    required this.song,
    required this.onTap,
    this.showArtist = true,
  });
  final SongInfo song;
  final VoidCallback onTap;
  final bool showArtist;

  @override
  Widget build(BuildContext context) {
    final parts = [
      if (showArtist && song.artist != null) song.artist!,
      if (song.durationMs != null) formatMs(song.durationMs!),
    ];
    return NavRow(
      leading: SizedBox(
        width: 34,
        child: song.track == null
            ? CoverArt(
                coverId: song.coverId,
                seed: song.title,
                size: 96,
                radius: 4,
                dimension: 34,
              )
            : Text(
                '${song.track}',
                textAlign: TextAlign.center,
                style: const TextStyle(color: SegueColors.darkMuted),
              ),
      ),
      title: song.title,
      subtitle: parts.isEmpty ? null : parts.join(' · '),
      trailing: const SizedBox.shrink(),
      onTap: onTap,
    );
  }
}

/// Play, play next and add to queue.
class QueueActions extends StatelessWidget {
  const QueueActions({
    super.key,
    required this.onPlay,
    required this.onPlayNext,
    required this.onAdd,
  });
  final VoidCallback onPlay;
  final VoidCallback onPlayNext;
  final VoidCallback onAdd;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        FilledButton.icon(
          key: const ValueKey('action-play'),
          onPressed: onPlay,
          icon: const Icon(Icons.play_arrow),
          label: Text(l.play),
        ),
        OutlinedButton.icon(
          key: const ValueKey('action-next'),
          onPressed: onPlayNext,
          icon: const Icon(Icons.queue_play_next),
          label: Text(l.playNext),
        ),
        OutlinedButton.icon(
          key: const ValueKey('action-add'),
          onPressed: onAdd,
          icon: const Icon(Icons.playlist_add),
          label: Text(l.addToQueue),
        ),
      ],
    );
  }
}

/// Spinner while loading, a message with Retry on error, else [data].
Widget asyncView<T>(
  BuildContext context,
  AsyncValue<T> value,
  Widget Function(T data) data, {
  required VoidCallback onRetry,
}) {
  final l = AppLocalizations.of(context);
  // A library that is not loaded errors on every fetch and is immediately
  // refetched when the desktop's load finishes; `when` would keep showing a
  // spinner for that loading-with-error state.
  if (value.hasError && isLibraryNotLoaded(value.error!)) {
    return Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        children: [
          const Icon(
            Icons.hourglass_empty,
            size: 20,
            color: SegueColors.darkMuted,
          ),
          const SizedBox(height: 8),
          Text(
            l.libraryNotLoaded,
            textAlign: TextAlign.center,
            style: const TextStyle(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 6),
          Text(
            l.libraryNotLoadedBody,
            textAlign: TextAlign.center,
            style: const TextStyle(color: SegueColors.darkMuted),
          ),
          const SizedBox(height: 8),
          OutlinedButton(onPressed: onRetry, child: Text(l.retry)),
        ],
      ),
    );
  }
  return value.when(
    data: data,
    loading: () => const Padding(
      padding: EdgeInsets.all(24),
      child: Center(child: CircularProgressIndicator()),
    ),
    error: (_, _) => Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        children: [
          Text(l.loadFailed, textAlign: TextAlign.center),
          const SizedBox(height: 8),
          OutlinedButton(onPressed: onRetry, child: Text(l.retry)),
        ],
      ),
    ),
  );
}

class TileIcon extends StatelessWidget {
  const TileIcon(this.icon, {super.key});
  final IconData icon;

  @override
  Widget build(BuildContext context) => Container(
    width: 40,
    height: 40,
    decoration: BoxDecoration(
      color: SegueColors.surfaceRaised,
      borderRadius: BorderRadius.circular(8),
    ),
    child: Icon(icon, size: 20),
  );
}
