import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:ndp_remote/data/discovery/discovery.dart';
import 'package:ndp_remote/data/pairing/pairing_payload.dart';
import 'package:ndp_remote/data/pairing/pairing_service.dart';
import 'package:ndp_remote/data/remote/remote_api.dart';
import 'package:ndp_remote/data/store/desktop_record.dart';
import 'package:ndp_remote/media/media_bridge.dart';
import 'package:ndp_remote/media/remote_handler.dart';
import 'package:ndp_remote/state/session.dart';

const fingerprint =
    'ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12';

DesktopRecord record({
  String id = 'desk1',
  String name = 'Studio desktop',
  String token = 'tok',
}) => DesktopRecord(
  id: id,
  name: name,
  token: token,
  fingerprint: fingerprint,
  addresses: const [HostPort('10.0.2.2', 47290)],
);

/// A server-side events socket the test drives.
class FakeSocket implements EventSocket {
  final _controller = StreamController<String>();
  @override
  int? closeCode;
  bool closed = false;

  @override
  Stream<String> get messages => _controller.stream;

  void send(Map<String, Object?> frame) => _controller.add(jsonEncode(frame));
  void sendRaw(String text) => _controller.add(text);

  /// The server closes the socket.
  Future<void> serverClose([int? code]) async {
    closeCode = code;
    await _controller.close();
  }

  @override
  Future<void> close() async {
    closed = true;
    if (!_controller.isClosed) await _controller.close();
  }
}

class SocketAttempt {
  SocketAttempt(this.address, this.since);
  final HostPort address;
  final int? since;
}

/// Hands out [FakeSocket]s and records how each connection was asked for.
class FakeSocketFactory {
  final attempts = <SocketAttempt>[];
  final sockets = <FakeSocket>[];

  /// While true, connecting throws (the desktop is unreachable).
  bool unreachable = false;

  /// Throw [RevokedException] (HTTP 401 on the upgrade).
  bool rejectToken = false;

  Future<EventSocket> call(
    DesktopRecord desktop,
    HostPort address,
    int? since,
  ) async {
    attempts.add(SocketAttempt(address, since));
    if (rejectToken) throw const RevokedException();
    if (unreachable) throw StateError('unreachable');
    final socket = FakeSocket();
    sockets.add(socket);
    return socket;
  }
}

Map<String, Object?> songJson(
  String id,
  String title, {
  bool loved = false,
  int durationMs = 200000,
}) => {
  'id': id,
  'title': title,
  'artist': 'Nina Example',
  'album': 'First Light',
  'albumId': 'al1',
  'artistId': 'ar1',
  'coverId': 'cv-$id',
  'durationMs': durationMs,
  'loved': loved,
  'playCount': 0,
  'rating': 0,
};

Map<String, Object?> queueItemJson(int uid, String id, String title) => {
  'uid': uid,
  'songId': id,
  'title': title,
  'artist': 'Nina Example',
};

Map<String, Object?> snapshotFrame(
  int seq, {
  String status = 'playing',
  int volume = 40,
  bool shuffle = false,
  String repeat = 'off',
  bool libraryLoaded = true,
  bool libraryLoading = false,
}) => {
  'seq': seq,
  'type': 'snapshot',
  'data': {
    'seq': seq,
    'serverConnected': true,
    'playback': {
      'buffering': false,
      'durationMs': 200000,
      'output': <String, Object?>{},
      'position': {'positionMs': 5000, 'atUnixMs': 1000000, 'rate': 1.0},
      'repeat': repeat,
      'shuffle': shuffle,
      'status': status,
      'volume': volume,
    },
    'nowPlaying': {'coverId': 'cv-s1', 'song': songJson('s1', 'Dawn Chorus')},
    'queue': {
      'version': 3,
      'current': 0,
      'items': [
        queueItemJson(1, 's1', 'Dawn Chorus'),
        queueItemJson(2, 's2', 'Morning Static'),
        queueItemJson(3, 's3', 'Headwind'),
      ],
    },
    'library': {
      'counts': {'albums': 2, 'artists': 1, 'playlists': 1, 'songs': 3},
      'libraries': <Object?>[],
      'load': libraryLoading
          ? {'status': 'loading', 'phase': 'songs', 'done': 5, 'total': 50}
          : {'status': 'idle'},
      'loadedAt': libraryLoaded ? '2026-12-05T13:32:00Z' : null,
    },
  },
};

/// A RemoteApi that records commands and serves a tiny library.
class FakeRemoteApi implements RemoteApi {
  final calls = <String>[];

  /// Answer library routes like a desktop that has not loaded its catalog.
  bool libraryNotLoaded = false;

  void _log(String call) => calls.add(call);

  void _checkLibrary() {
    if (libraryNotLoaded) throw const LibraryNotLoadedException();
  }

  @override
  Future<void> play() async => _log('play');
  @override
  Future<void> pause() async => _log('pause');
  @override
  Future<void> next() async => _log('next');
  @override
  Future<void> previous() async => _log('previous');
  @override
  Future<void> seek(int positionMs) async => _log('seek $positionMs');
  @override
  Future<void> setVolume(int volume) async => _log('volume $volume');
  @override
  Future<void> setMode({bool? shuffle, String? repeat}) async =>
      _log('mode shuffle=$shuffle repeat=$repeat');
  @override
  Future<void> love(String songId, bool loved) async =>
      _log('love $songId $loved');
  @override
  Future<Map<String, Object?>> queue() async => {'version': 9, 'items': []};
  @override
  Future<void> jump(int index) async => _log('jump $index');
  @override
  Future<void> removeFromQueue(int index) async => _log('remove $index');
  @override
  Future<void> moveInQueue(int from, int to) async => _log('move $from $to');
  @override
  Future<void> replaceQueue(
    QueueSource source, {
    bool play = true,
    int startIndex = 0,
  }) async => _log('replace ${jsonEncode(source.toJson())} @$startIndex');
  @override
  Future<void> addToQueue(QueueSource source, {required bool next}) async =>
      _log('add ${jsonEncode(source.toJson())} next=$next');

  static final album1 = AlbumInfo(
    id: 'al1',
    name: 'First Light',
    artist: 'Nina Example',
    artistId: 'ar1',
    durationMs: 360000,
    loved: false,
    rating: 0,
    songCount: 2,
    year: 2020,
  );
  static final album2 = AlbumInfo(
    id: 'al2',
    name: 'Second Wind',
    artist: 'Nina Example',
    artistId: 'ar1',
    durationMs: 180000,
    loved: false,
    rating: 0,
    songCount: 1,
  );
  static final artist1 = ArtistInfo(
    id: 'ar1',
    name: 'Nina Example',
    albumCount: 2,
    songCount: 3,
    loved: false,
  );
  static final playlist1 = PlaylistInfo(
    id: 'p1',
    name: 'Road Trip',
    durationMs: 380000,
    public: true,
    songCount: 2,
    smart: false,
  );
  static final smart1 = PlaylistInfo(
    id: 'p2',
    name: 'Recent Loves',
    durationMs: 0,
    public: false,
    songCount: 0,
    smart: true,
  );
  static SongInfo song(String id, String title, int track) => SongInfo(
    id: id,
    title: title,
    artist: 'Nina Example',
    track: track,
    durationMs: 180000,
    loved: false,
    playCount: 0,
    rating: 0,
  );

  @override
  Future<AlbumPage> albums({
    int offset = 0,
    int limit = 60,
    String? sort,
  }) async {
    _checkLibrary();
    return AlbumPage(
      items: [album2, album1],
      limit: limit,
      offset: offset,
      total: 2,
    );
  }

  @override
  Future<AlbumDetail> album(String id) async {
    _checkLibrary();
    return AlbumDetail(
      album: id == 'al1' ? album1 : album2,
      songs: [song('s1', 'Dawn Chorus', 1), song('s2', 'Morning Static', 2)],
    );
  }

  @override
  Future<ArtistPage> artists({int offset = 0, int limit = 100}) async {
    _checkLibrary();
    return ArtistPage(items: [artist1], limit: limit, offset: offset, total: 1);
  }

  @override
  Future<ArtistDetail> artist(String id) async {
    _checkLibrary();
    return ArtistDetail(artist: artist1, albums: [album1, album2]);
  }

  @override
  Future<SearchResponse> search(String query, {int limit = 20}) async {
    _checkLibrary();
    return SearchResponse(
      albums: [album1],
      artists: [artist1],
      playlists: [playlist1],
      songs: [song('s1', 'Dawn Chorus', 1)],
    );
  }

  @override
  Future<List<PlaylistInfo>> playlists() async {
    _checkLibrary();
    return [playlist1, smart1];
  }

  @override
  Future<PlaylistDetail> playlist(String id) async {
    _checkLibrary();
    return id == 'p2'
        ? PlaylistDetail(
            playlist: smart1,
            smart: true,
            songs: const [],
            rules: {
              'all': [
                {
                  'contains': {'title': 'love'},
                },
                {
                  'any': [
                    {
                      'gt': {'rating': 3},
                    },
                    {
                      'inTheLast': {'dateadded': 30},
                    },
                  ],
                },
              ],
              'sort': 'title',
              'limit': 100,
            },
          )
        : PlaylistDetail(
            playlist: playlist1,
            smart: false,
            songs: [song('s1', 'Dawn Chorus', 1)],
          );
  }

  @override
  Future<Lyrics> lyrics(String songId) async => Lyrics(
    synced: true,
    lines: [
      LyricLine(startMs: 0, text: 'First line'),
      LyricLine(startMs: 4000, text: 'Second line'),
      LyricLine(startMs: 60000, text: 'Third line'),
    ],
  );
  @override
  Future<Uint8List> artwork(String id, {int? size}) async => Uint8List(0);
  @override
  Future<DateTime?> serverDate() async => null;
}

class FakePairingService implements PairingService {
  final proofs = <String>[];
  String seenFingerprint = fingerprint;
  PairingException? failWith;
  bool probeFails = false;
  int pairAttempts = 0;

  @override
  Future<String> probe(HostPort address) async {
    if (probeFails) {
      throw const PairingException(PairingFailure.unreachable);
    }
    return seenFingerprint;
  }

  @override
  Future<DesktopRecord> pairWithQr(PairingPayload payload) async {
    pairAttempts++;
    if (failWith != null) throw failWith!;
    return DesktopRecord(
      id: 'qr-desk',
      name: payload.name,
      token: 'qr-token',
      fingerprint: payload.fingerprint,
      addresses: payload.addresses,
    );
  }

  @override
  Future<DesktopRecord> pairWithTypedCode({
    required HostPort address,
    required String fingerprintSeen,
    required String code,
  }) async {
    pairAttempts++;
    proofs.add('$address|$fingerprintSeen|$code');
    if (failWith != null) throw failWith!;
    return DesktopRecord(
      id: 'typed-desk',
      name: 'Typed desktop',
      token: 'typed-token',
      fingerprint: fingerprintSeen,
      addresses: [address],
    );
  }
}

class FakeDiscovery implements DiscoveryService {
  FakeDiscovery(this.desktops, {this.fail = false});
  final List<DiscoveredDesktop> desktops;
  final bool fail;

  @override
  Stream<List<DiscoveredDesktop>> discover() {
    if (fail) return Stream.error(StateError('no mdns'));
    return Stream.value(desktops);
  }
}

class NoopMediaSession implements MediaSession {
  final events = <String>[];
  @override
  Future<void> start(MediaActions actions) async => events.add('start');
  @override
  void publish(Session session, Duration position) => events.add('publish');
  @override
  Future<void> stop() async => events.add('stop');
}

class FakeNetwork implements NetworkWatcher {
  final controller = StreamController<void>.broadcast();
  @override
  Stream<void> get changes => controller.stream;
}
