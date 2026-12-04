import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../l10n/app_localizations.dart';
import '../../state/library_providers.dart';
import '../theme.dart';
import '../widgets/commands.dart';
import '../widgets/cover_art.dart';
import '../widgets/empty_state.dart';
import '../widgets/library_widgets.dart';
import '../../data/remote/remote_api.dart';

enum LibraryTab { playlists, albums, artists }

class LibraryPage extends ConsumerStatefulWidget {
  const LibraryPage({super.key});

  @override
  ConsumerState<LibraryPage> createState() => _LibraryPageState();
}

class _LibraryPageState extends ConsumerState<LibraryPage> {
  final _controller = TextEditingController();
  Timer? _debounce;
  String _query = '';
  LibraryTab _tab = LibraryTab.playlists;

  @override
  void dispose() {
    _debounce?.cancel();
    _controller.dispose();
    super.dispose();
  }

  void _onChanged(String text) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), () {
      if (mounted) setState(() => _query = text.trim());
    });
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return ConnectionGate(
      builder: (context) => ListView(
        padding: const EdgeInsets.fromLTRB(16, 15, 16, 18),
        children: [
          Text(
            l.navLibrary,
            style: const TextStyle(fontSize: 34, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 4),
          LibraryStatusLine(onRetry: () => _refreshLibrary(ref)),
          const SizedBox(height: 10),
          TextField(
            key: const ValueKey('library-search'),
            controller: _controller,
            onChanged: _onChanged,
            textInputAction: TextInputAction.search,
            decoration: InputDecoration(
              hintText: l.searchHint,
              prefixIcon: const Icon(Icons.search, size: 20),
              suffixIcon: _controller.text.isEmpty
                  ? null
                  : IconButton(
                      tooltip: l.clearSearch,
                      icon: const Icon(Icons.close, size: 18),
                      onPressed: () {
                        _controller.clear();
                        setState(() => _query = '');
                      },
                    ),
            ),
          ),
          const SizedBox(height: 10),
          _Tabs(tab: _tab, onChanged: (t) => setState(() => _tab = t)),
          const SizedBox(height: 15),
          if (_query.isEmpty)
            _Browse(tab: _tab)
          else
            _Results(query: _query, tab: _tab),
        ],
      ),
    );
  }
}

class _Tabs extends StatelessWidget {
  const _Tabs({required this.tab, required this.onChanged});
  final LibraryTab tab;
  final ValueChanged<LibraryTab> onChanged;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final labels = {
      LibraryTab.playlists: l.tabPlaylists,
      LibraryTab.albums: l.tabAlbums,
      LibraryTab.artists: l.tabArtists,
    };
    return Row(
      children: [
        for (final entry in labels.entries) ...[
          Expanded(
            child: Semantics(
              selected: tab == entry.key,
              button: true,
              child: OutlinedButton(
                key: ValueKey('tab-${entry.key.name}'),
                onPressed: () => onChanged(entry.key),
                style: OutlinedButton.styleFrom(
                  minimumSize: const Size(0, 44),
                  backgroundColor: tab == entry.key
                      ? const Color(0xFF2B2358)
                      : null,
                  side: BorderSide(
                    color: tab == entry.key
                        ? SegueColors.actionDark
                        : SegueColors.controlLine,
                  ),
                ),
                child: Text(entry.value),
              ),
            ),
          ),
          if (entry.key != LibraryTab.artists) const SizedBox(width: 6),
        ],
      ],
    );
  }
}

/// Re-asks every library list after a "not loaded" answer. When the desktop
/// finishes loading it also bumps the revision, so lists reload on their own.
void _refreshLibrary(WidgetRef ref) {
  ref.invalidate(recentAlbumsProvider);
  ref.invalidate(allAlbumsProvider);
  ref.invalidate(allArtistsProvider);
  ref.invalidate(playlistsProvider);
  ref.invalidate(searchProvider);
}

void _openAlbum(BuildContext context, String id) =>
    context.push('/library/album/${Uri.encodeComponent(id)}');
void _openArtist(BuildContext context, String id) =>
    context.push('/library/artist/${Uri.encodeComponent(id)}');
void _openPlaylist(BuildContext context, String id) =>
    context.push('/library/playlist/${Uri.encodeComponent(id)}');

class _Browse extends ConsumerWidget {
  const _Browse({required this.tab});
  final LibraryTab tab;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    switch (tab) {
      case LibraryTab.playlists:
        final playlists = ref.watch(playlistsProvider);
        final recent = ref.watch(recentAlbumsProvider);
        return Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              l.tabPlaylists,
              style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 7),
            asyncView(
              context,
              playlists,
              onRetry: () => ref.invalidate(playlistsProvider),
              (items) => items.isEmpty
                  ? Text(
                      l.noPlaylists,
                      style: const TextStyle(color: SegueColors.darkMuted),
                    )
                  : Column(children: [for (final p in items) _PlaylistRow(p)]),
            ),
            SectionTitle(l.recentlyAdded),
            asyncView(
              context,
              recent,
              onRetry: () => ref.invalidate(recentAlbumsProvider),
              (items) => AlbumGrid(
                albums: items.take(6).toList(),
                onOpen: (a) => _openAlbum(context, a.id),
              ),
            ),
          ],
        );
      case LibraryTab.albums:
        final albums = ref.watch(allAlbumsProvider);
        return asyncView(
          context,
          albums,
          onRetry: () => ref.invalidate(allAlbumsProvider),
          (items) => items.isEmpty
              ? Text(l.noAlbums)
              : AlbumGrid(
                  albums: items,
                  onOpen: (a) => _openAlbum(context, a.id),
                ),
        );
      case LibraryTab.artists:
        final artists = ref.watch(allArtistsProvider);
        return asyncView(
          context,
          artists,
          onRetry: () => ref.invalidate(allArtistsProvider),
          (items) => items.isEmpty
              ? Text(l.noArtists)
              : Column(children: [for (final a in items) _ArtistRow(a)]),
        );
    }
  }
}

class _PlaylistRow extends StatelessWidget {
  const _PlaylistRow(this.playlist);
  final PlaylistInfo playlist;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return NavRow(
      leading: Container(
        width: 34,
        height: 34,
        decoration: BoxDecoration(
          color: SegueColors.surfaceRaised,
          borderRadius: BorderRadius.circular(4),
        ),
        child: Icon(playlist.smart ? Icons.tune : Icons.queue_music, size: 20),
      ),
      title: playlist.name,
      subtitle: l.songCount(playlist.songCount),
      onTap: () => _openPlaylist(context, playlist.id),
    );
  }
}

class _ArtistRow extends StatelessWidget {
  const _ArtistRow(this.artist);
  final ArtistInfo artist;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return NavRow(
      leading: CoverArt(
        coverId: artist.coverId,
        seed: artist.name,
        size: 96,
        radius: 17,
        dimension: 34,
      ),
      title: artist.name,
      subtitle: l.albumCount(artist.albumCount),
      onTap: () => _openArtist(context, artist.id),
    );
  }
}

class _Results extends ConsumerWidget {
  const _Results({required this.query, required this.tab});
  final String query;
  final LibraryTab tab;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final results = ref.watch(searchProvider(query));
    return asyncView(
      context,
      results,
      onRetry: () => ref.invalidate(searchProvider(query)),
      (found) {
        if (found == null) return const SizedBox.shrink();
        final children = <Widget>[];
        switch (tab) {
          case LibraryTab.playlists:
            children.addAll([
              SectionTitle(l.tabPlaylists),
              if (found.playlists.isEmpty) Text(l.noPlaylistsMatch),
              for (final p in found.playlists) _PlaylistRow(p),
            ]);
          case LibraryTab.albums:
            children.addAll([
              SectionTitle(l.tabAlbums),
              if (found.albums.isEmpty)
                Text(l.noAlbumsMatch)
              else
                AlbumGrid(
                  albums: found.albums,
                  onOpen: (a) => _openAlbum(context, a.id),
                ),
            ]);
          case LibraryTab.artists:
            children.addAll([
              SectionTitle(l.tabArtists),
              if (found.artists.isEmpty) Text(l.noArtistsMatch),
              for (final a in found.artists) _ArtistRow(a),
            ]);
        }
        if (found.songs.isNotEmpty) {
          children.add(SectionTitle(l.songs));
          for (final song in found.songs) {
            children.add(
              SongTile(
                song: song,
                onTap: () => sendCommand(
                  context,
                  ref,
                  (api) => api.replaceQueue(SongsSource([song.id])),
                ),
              ),
            );
          }
        }
        return Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: children,
        );
      },
    );
  }
}
