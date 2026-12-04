import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../data/remote/remote_api.dart';
import 'session.dart';

/// Watches the API and the library revision, so every list below reloads
/// when the desktop connects, reconnects or finishes a load.
({RemoteApi? api, int revision}) _source(Ref ref) {
  final api = ref.watch(apiProvider);
  final revision = ref.watch(
    sessionProvider.select((s) => s.data?.libraryRevision ?? 0),
  );
  return (api: api, revision: revision);
}

final recentAlbumsProvider = FutureProvider.autoDispose<List<AlbumInfo>>((
  ref,
) async {
  final (:api, revision: _) = _source(ref);
  if (api == null) return const [];
  return (await api.albums(limit: 200, sort: 'recentlyAdded')).items;
});

final allAlbumsProvider = FutureProvider.autoDispose<List<AlbumInfo>>((
  ref,
) async {
  final (:api, revision: _) = _source(ref);
  if (api == null) return const [];
  return (await api.albums(limit: 200, sort: 'name')).items;
});

final allArtistsProvider = FutureProvider.autoDispose<List<ArtistInfo>>((
  ref,
) async {
  final (:api, revision: _) = _source(ref);
  if (api == null) return const [];
  return (await api.artists(limit: 200)).items;
});

final playlistsProvider = FutureProvider.autoDispose<List<PlaylistInfo>>((
  ref,
) async {
  final (:api, revision: _) = _source(ref);
  if (api == null) return const [];
  return api.playlists();
});

final searchProvider = FutureProvider.autoDispose
    .family<SearchResponse?, String>((ref, query) async {
      final (:api, revision: _) = _source(ref);
      if (api == null || query.trim().isEmpty) return null;
      return api.search(query.trim());
    });

final albumDetailProvider = FutureProvider.autoDispose
    .family<AlbumDetail, String>((ref, id) async {
      final (:api, revision: _) = _source(ref);
      if (api == null) throw StateError('offline');
      return api.album(id);
    });

final artistDetailProvider = FutureProvider.autoDispose
    .family<ArtistDetail, String>((ref, id) async {
      final (:api, revision: _) = _source(ref);
      if (api == null) throw StateError('offline');
      return api.artist(id);
    });

final playlistDetailProvider = FutureProvider.autoDispose
    .family<PlaylistDetail, String>((ref, id) async {
      final (:api, revision: _) = _source(ref);
      if (api == null) throw StateError('offline');
      return api.playlist(id);
    });

/// Lyrics of a song; null when the desktop has none.
final lyricsProvider = FutureProvider.autoDispose.family<Lyrics?, String>((
  ref,
  songId,
) async {
  final api = ref.watch(apiProvider);
  if (api == null) return null;
  try {
    return await api.lyrics(songId);
  } on Object {
    return null;
  }
});
