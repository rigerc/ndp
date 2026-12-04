import 'dart:io' show HttpDate;
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:segue_remote_api/segue_remote_api.dart' as gen;

export 'package:segue_remote_api/segue_remote_api.dart'
    show
        AlbumDetail,
        AlbumInfo,
        AlbumPage,
        ArtistDetail,
        ArtistInfo,
        ArtistPage,
        LyricLine,
        Lyrics,
        PlaylistDetail,
        PlaylistInfo,
        SearchResponse,
        SongInfo;

/// The desktop has not finished loading its library, so its library routes
/// answer 409 `libraryNotLoaded`. Screens show a loading/retry state instead
/// of an empty library.
class LibraryNotLoadedException implements Exception {
  const LibraryNotLoadedException();

  @override
  String toString() => 'LibraryNotLoadedException';
}

/// The problem type the desktop uses for [LibraryNotLoadedException].
const libraryNotLoadedType = 'urn:segue:problem:libraryNotLoaded';

/// Whether [error] is the desktop's "library not loaded" answer. The type is
/// preferred; a bare 409 on a library route is enough.
bool isLibraryNotLoaded(Object error) {
  if (error is LibraryNotLoadedException) return true;
  if (error is! DioException || error.response?.statusCode != 409) {
    return false;
  }
  final data = error.response?.data;
  if (data is Map) {
    final type = data['type'];
    return type == null || type == libraryNotLoadedType;
  }
  return true;
}

Future<T> _libraryCall<T>(Future<T> Function() call) async {
  try {
    return await call();
  } on DioException catch (error) {
    if (isLibraryNotLoaded(error)) throw const LibraryNotLoadedException();
    rethrow;
  }
}

/// What to put in the queue. Hand-written because the generated model of the
/// tagged `QueueSource` union cannot be built correctly.
sealed class QueueSource {
  const QueueSource();
  Map<String, Object?> toJson();
}

class AlbumSource extends QueueSource {
  const AlbumSource(this.id);
  final String id;
  @override
  Map<String, Object?> toJson() => {'type': 'album', 'id': id};
}

class ArtistSource extends QueueSource {
  const ArtistSource(this.id);
  final String id;
  @override
  Map<String, Object?> toJson() => {'type': 'artist', 'id': id};
}

class PlaylistSource extends QueueSource {
  const PlaylistSource(this.id, {this.smart = false});
  final String id;
  final bool smart;
  @override
  Map<String, Object?> toJson() => {
    'type': smart ? 'smartPlaylist' : 'playlist',
    'id': id,
  };
}

class SongsSource extends QueueSource {
  const SongsSource(this.ids, {this.name});
  final List<String> ids;
  final String? name;
  @override
  Map<String, Object?> toJson() => {
    'type': 'songs',
    'ids': ids,
    if (name != null) 'name': name,
  };
}

/// Everything the app asks of the desktop. The real implementation talks
/// HTTPS; widget tests use a fake.
abstract class RemoteApi {
  // Transport.
  Future<void> play();
  Future<void> pause();
  Future<void> next();
  Future<void> previous();
  Future<void> seek(int positionMs);
  Future<void> setVolume(int volume);

  /// Sets shuffle and/or repeat (`off`, `all`, `one`).
  Future<void> setMode({bool? shuffle, String? repeat});
  Future<void> love(String songId, bool loved);

  // Queue.
  Future<Map<String, Object?>> queue();
  Future<void> jump(int index);
  Future<void> removeFromQueue(int index);
  Future<void> moveInQueue(int from, int to);
  Future<void> replaceQueue(
    QueueSource source, {
    bool play = true,
    int startIndex = 0,
  });
  Future<void> addToQueue(QueueSource source, {required bool next});

  // Library.
  Future<gen.AlbumPage> albums({int offset = 0, int limit = 60, String? sort});
  Future<gen.AlbumDetail> album(String id);
  Future<gen.ArtistPage> artists({int offset = 0, int limit = 100});
  Future<gen.ArtistDetail> artist(String id);
  Future<gen.SearchResponse> search(String query, {int limit = 20});
  Future<List<gen.PlaylistInfo>> playlists();
  Future<gen.PlaylistDetail> playlist(String id);
  Future<gen.Lyrics> lyrics(String songId);
  Future<Uint8List> artwork(String id, {int? size});

  /// The desktop's clock from the `Date` header of a cheap public request,
  /// or null. Used to estimate the clock offset for the seek bar.
  Future<DateTime?> serverDate();
}

/// [RemoteApi] over a pinned [Dio] and the generated client.
class DioRemoteApi implements RemoteApi {
  DioRemoteApi(Dio dio)
    : _dio = dio,
      _api = gen.SegueRemoteApi(dio: dio, interceptors: const []);

  final Dio _dio;
  final gen.SegueRemoteApi _api;

  @override
  Future<DateTime?> serverDate() async {
    final r = await _dio.get<Object>('/remote/v1/capabilities');
    final date = r.headers.value('date');
    if (date == null) return null;
    try {
      return HttpDate.parse(date);
    } on Object {
      return null;
    }
  }

  @override
  Future<void> play() => _api.getPlayerApi().play();
  @override
  Future<void> pause() => _api.getPlayerApi().pause();
  @override
  Future<void> next() => _api.getPlayerApi().next();
  @override
  Future<void> previous() => _api.getPlayerApi().previous();
  @override
  Future<void> seek(int positionMs) => _api.getPlayerApi().seek(
    seekRequest: gen.SeekRequest(positionMs: positionMs),
  );
  @override
  Future<void> setVolume(int volume) => _api.getPlayerApi().setVolume(
    volumeRequest: gen.VolumeRequest(volume: volume.clamp(0, 100)),
  );

  // The mode body is built by hand so an unknown `repeat` is never sent
  // through a closed enum.
  @override
  Future<void> setMode({bool? shuffle, String? repeat}) => _dio.put<void>(
    '/remote/v1/player/mode',
    data: {'shuffle': ?shuffle, 'repeat': ?repeat},
  );

  @override
  Future<void> love(String songId, bool loved) => _api.getSongsApi().loveSong(
    id: songId,
    loveRequest: gen.LoveRequest(loved: loved),
  );

  @override
  Future<Map<String, Object?>> queue() async {
    final r = await _dio.get<Map<String, Object?>>('/remote/v1/queue');
    return r.data ?? const {};
  }

  @override
  Future<void> jump(int index) =>
      _dio.post<void>('/remote/v1/queue/jump', data: {'index': index});

  @override
  Future<void> removeFromQueue(int index) =>
      _dio.delete<void>('/remote/v1/queue/items/$index');

  @override
  Future<void> moveInQueue(int from, int to) =>
      _dio.post<void>('/remote/v1/queue/move', data: {'from': from, 'to': to});

  @override
  Future<void> replaceQueue(
    QueueSource source, {
    bool play = true,
    int startIndex = 0,
  }) => _dio.post<void>(
    '/remote/v1/queue/replace',
    data: {'source': source.toJson(), 'play': play, 'startIndex': startIndex},
  );

  @override
  Future<void> addToQueue(QueueSource source, {required bool next}) =>
      _dio.post<void>(
        '/remote/v1/queue/items',
        data: {'source': source.toJson(), 'position': next ? 'next' : 'last'},
      );

  @override
  Future<gen.AlbumPage> albums({
    int offset = 0,
    int limit = 60,
    String? sort,
  }) async => _libraryCall(
    () async => (await _api.getLibraryApi().listAlbums(
      offset: offset,
      limit: limit,
      sort: _albumSort(sort),
    )).data!,
  );

  /// Maps a sort name to the spec's enum; unknown names fall back to the
  /// server default.
  static gen.AlbumSortParam? _albumSort(String? sort) => gen
      .AlbumSortParam
      .values
      .where((value) => value.value == sort)
      .firstOrNull;

  @override
  Future<gen.AlbumDetail> album(String id) => _libraryCall(
    () async => (await _api.getLibraryApi().getAlbum(id: id)).data!,
  );

  @override
  Future<gen.ArtistPage> artists({int offset = 0, int limit = 100}) =>
      _libraryCall(
        () async => (await _api.getLibraryApi().listArtists(
          offset: offset,
          limit: limit,
        )).data!,
      );

  @override
  Future<gen.ArtistDetail> artist(String id) => _libraryCall(
    () async => (await _api.getLibraryApi().getArtist(id: id)).data!,
  );

  @override
  Future<gen.SearchResponse> search(String query, {int limit = 20}) =>
      _libraryCall(
        () async =>
            (await _api.getLibraryApi().search(q: query, limit: limit)).data!,
      );

  @override
  Future<List<gen.PlaylistInfo>> playlists() => _libraryCall(
    () async => (await _api.getPlaylistsApi().listPlaylists()).data!.items,
  );

  @override
  Future<gen.PlaylistDetail> playlist(String id) => _libraryCall(
    () async => (await _api.getPlaylistsApi().getPlaylist(id: id)).data!,
  );

  @override
  Future<gen.Lyrics> lyrics(String songId) async =>
      (await _api.getSongsApi().getLyrics(id: songId)).data!;

  @override
  Future<Uint8List> artwork(String id, {int? size}) async =>
      (await _api.getArtworkApi().getArtwork(id: id, size: size)).data!;
}
