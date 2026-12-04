// Hand-written, tolerant models for the events WebSocket and the state the
// phone keeps.
//
// The generated client (`segue_remote_api`) turns the tagged unions
// (`WsMessage`, `QueuePatch`, `LibraryEvent`, `LoadStatus`, `QueueSource`)
// into one class with every field required, and its enums are closed, so a
// new `type`, `op` or `repeat` value from a newer desktop would throw. The
// API says every enum is open: an unknown value must be ignored, not fail.
// Everything the socket carries is therefore parsed here from raw JSON, and
// unknown variants become `Unknown...` values that change nothing.

import 'dart:convert';

typedef Json = Map<String, Object?>;

int? _int(Object? v) => v is num ? v.toInt() : null;
String? _str(Object? v) => v is String ? v : null;
bool _bool(Object? v, {bool or = false}) => v is bool ? v : or;
Json? _map(Object? v) => v is Map ? v.cast<String, Object?>() : null;
List<Object?> _list(Object? v) => v is List ? v : const [];

/// A playback position tied to the desktop's wall clock: the position now is
/// `positionMs + rate * (now - atUnixMs)`.
class PositionAnchor {
  const PositionAnchor({
    required this.positionMs,
    required this.atUnixMs,
    required this.rate,
  });

  static const zero = PositionAnchor(positionMs: 0, atUnixMs: 0, rate: 0);

  final int positionMs;
  final int atUnixMs;
  final double rate;

  static PositionAnchor parse(Object? json) {
    final m = _map(json);
    if (m == null) return zero;
    return PositionAnchor(
      positionMs: _int(m['positionMs']) ?? 0,
      atUnixMs: _int(m['atUnixMs']) ?? 0,
      rate: (m['rate'] as num?)?.toDouble() ?? 0,
    );
  }
}

/// The song the desktop is playing.
class Track {
  const Track({
    required this.id,
    required this.title,
    this.artist,
    this.album,
    this.albumId,
    this.artistId,
    this.coverId,
    this.durationMs,
    this.loved = false,
  });

  final String id;
  final String title;
  final String? artist;
  final String? album;
  final String? albumId;
  final String? artistId;
  final String? coverId;
  final int? durationMs;
  final bool loved;

  Track copyWith({bool? loved}) => Track(
    id: id,
    title: title,
    artist: artist,
    album: album,
    albumId: albumId,
    artistId: artistId,
    coverId: coverId,
    durationMs: durationMs,
    loved: loved ?? this.loved,
  );

  static Track? parse(Object? json) {
    final m = _map(json);
    final id = _str(m?['id']);
    if (m == null || id == null) return null;
    return Track(
      id: id,
      title: _str(m['title']) ?? '',
      artist: _str(m['artist']),
      album: _str(m['album']),
      albumId: _str(m['albumId']),
      artistId: _str(m['artistId']),
      coverId: _str(m['coverId']),
      durationMs: _int(m['durationMs']),
      loved: _bool(m['loved']),
    );
  }
}

class NowPlaying {
  const NowPlaying({this.song, this.coverId});

  static const none = NowPlaying();

  final Track? song;
  final String? coverId;

  static NowPlaying parse(Object? json) {
    final m = _map(json);
    if (m == null) return none;
    return NowPlaying(
      song: Track.parse(m['song']),
      coverId: _str(m['coverId']),
    );
  }
}

class QueueEntry {
  const QueueEntry({
    required this.uid,
    required this.songId,
    required this.title,
    this.artist,
    this.album,
    this.coverId,
    this.durationMs,
  });

  final int uid;
  final String songId;
  final String title;
  final String? artist;
  final String? album;
  final String? coverId;
  final int? durationMs;

  static QueueEntry? parse(Object? json) {
    final m = _map(json);
    final songId = _str(m?['songId']);
    final uid = _int(m?['uid']);
    if (m == null || songId == null || uid == null) return null;
    return QueueEntry(
      uid: uid,
      songId: songId,
      title: _str(m['title']) ?? '',
      artist: _str(m['artist']),
      album: _str(m['album']),
      coverId: _str(m['coverId']),
      durationMs: _int(m['durationMs']),
    );
  }

  static List<QueueEntry> parseList(Object? json) => [
    for (final e in _list(json)) ?parse(e),
  ];
}

/// `status` is one of `playing`, `paused`, `stopped`; `repeat` one of `off`,
/// `all`, `one`. Both are open: anything else is kept as text and treated as
/// the quiet default.
class PlaybackModel {
  const PlaybackModel({
    this.status = 'stopped',
    this.shuffle = false,
    this.repeat = 'off',
    this.volume = 100,
    this.buffering = false,
    this.durationMs,
    this.position = PositionAnchor.zero,
  });

  final String status;
  final bool shuffle;
  final String repeat;
  final int volume;
  final bool buffering;
  final int? durationMs;
  final PositionAnchor position;

  bool get playing => status == 'playing';

  PlaybackModel copyWith({
    bool? shuffle,
    String? repeat,
    int? volume,
    String? status,
    PositionAnchor? position,
  }) => PlaybackModel(
    status: status ?? this.status,
    shuffle: shuffle ?? this.shuffle,
    repeat: repeat ?? this.repeat,
    volume: volume ?? this.volume,
    buffering: buffering,
    durationMs: durationMs,
    position: position ?? this.position,
  );

  static PlaybackModel parse(Object? json) {
    final m = _map(json);
    if (m == null) return const PlaybackModel();
    return PlaybackModel(
      status: _str(m['status']) ?? 'stopped',
      shuffle: _bool(m['shuffle']),
      repeat: _str(m['repeat']) ?? 'off',
      volume: (_int(m['volume']) ?? 100).clamp(0, 100),
      buffering: _bool(m['buffering']),
      durationMs: _int(m['durationMs']),
      position: PositionAnchor.parse(m['position']),
    );
  }
}

class QueueModel {
  const QueueModel({
    this.version = 0,
    this.current,
    this.items = const [],
    this.sourceName,
    this.stale = false,
  });

  final int version;

  /// Index of the playing entry, or null.
  final int? current;
  final List<QueueEntry> items;
  final String? sourceName;

  /// True when an event could not be applied (unknown `op`, `meta`, an
  /// index out of range): the caller should reload with `GET /queue`.
  final bool stale;

  QueueModel copyWith({
    int? version,
    Object? current = _keep,
    List<QueueEntry>? items,
    bool? stale,
  }) => QueueModel(
    version: version ?? this.version,
    current: identical(current, _keep) ? this.current : current as int?,
    items: items ?? this.items,
    sourceName: sourceName,
    stale: stale ?? this.stale,
  );

  static const _keep = Object();

  static QueueModel parse(Object? json) {
    final m = _map(json);
    if (m == null) return const QueueModel();
    return QueueModel(
      version: _int(m['version']) ?? 0,
      current: _int(m['current']),
      items: QueueEntry.parseList(m['items']),
      sourceName: _str(_map(m['source'])?['name']),
    );
  }
}

/// Library load progress (`LoadStatus`: `idle` or `loading {phase, done,
/// total}`; open). An unknown `status` is treated as idle.
class LoadModel {
  const LoadModel({this.loading = false, this.phase, this.done, this.total});

  final bool loading;
  final String? phase;
  final int? done;
  final int? total;

  static LoadModel parse(Object? json) {
    final m = _map(json);
    if (m == null || m['status'] != 'loading') return const LoadModel();
    return LoadModel(
      loading: true,
      phase: _str(m['phase']),
      done: _int(m['done']),
      total: _int(m['total']),
    );
  }
}

class LibraryModel {
  const LibraryModel({
    this.load = const LoadModel(),
    this.loadedAt,
    this.error,
    this.songs = 0,
    this.albums = 0,
    this.artists = 0,
    this.playlists = 0,
  });

  final LoadModel load;

  /// When the desktop last finished loading its library; null until then.
  final DateTime? loadedAt;

  /// The last load error, when it failed.
  final String? error;
  final int songs;
  final int albums;
  final int artists;
  final int playlists;

  /// Whether library routes can be asked for content yet.
  bool get loaded => loadedAt != null;

  LibraryModel copyWith({
    LoadModel? load,
    Object? loadedAt = _keep,
    Object? error = _keep,
    int? songs,
    int? albums,
    int? artists,
    int? playlists,
  }) => LibraryModel(
    load: load ?? this.load,
    loadedAt: identical(loadedAt, _keep)
        ? this.loadedAt
        : loadedAt as DateTime?,
    error: identical(error, _keep) ? this.error : error as String?,
    songs: songs ?? this.songs,
    albums: albums ?? this.albums,
    artists: artists ?? this.artists,
    playlists: playlists ?? this.playlists,
  );

  static const _keep = Object();

  static LibraryModel parse(Object? json) {
    final m = _map(json);
    if (m == null) return const LibraryModel();
    final counts = _map(m['counts']);
    return LibraryModel(
      load: LoadModel.parse(m['load']),
      loadedAt: DateTime.tryParse(_str(m['loadedAt']) ?? ''),
      error: _str(m['error']),
      songs: _int(counts?['songs']) ?? 0,
      albums: _int(counts?['albums']) ?? 0,
      artists: _int(counts?['artists']) ?? 0,
      playlists: _int(counts?['playlists']) ?? 0,
    );
  }
}

/// Everything the phone knows about the desktop's player.
class DesktopState {
  const DesktopState({
    this.seq = 0,
    this.serverConnected = true,
    this.playback = const PlaybackModel(),
    this.nowPlaying = NowPlaying.none,
    this.queue = const QueueModel(),
    this.library = const LibraryModel(),
    this.libraryRevision = 0,
  });

  final int seq;
  final bool serverConnected;
  final PlaybackModel playback;
  final NowPlaying nowPlaying;
  final QueueModel queue;
  final LibraryModel library;

  /// Rises when the desktop's library changed (load finished, playlists
  /// changed), so lists the phone shows can reload.
  final int libraryRevision;

  Track? get track => nowPlaying.song;

  DesktopState copyWith({
    int? seq,
    PlaybackModel? playback,
    NowPlaying? nowPlaying,
    QueueModel? queue,
    LibraryModel? library,
    int? libraryRevision,
  }) => DesktopState(
    seq: seq ?? this.seq,
    serverConnected: serverConnected,
    playback: playback ?? this.playback,
    nowPlaying: nowPlaying ?? this.nowPlaying,
    queue: queue ?? this.queue,
    library: library ?? this.library,
    libraryRevision: libraryRevision ?? this.libraryRevision,
  );

  /// The state after [message]. Unknown message kinds only advance [seq].
  DesktopState apply(WsMessage message) {
    switch (message) {
      case SnapshotMessage(:final state):
        return state.copyWith(
          seq: message.seq,
          libraryRevision: libraryRevision + 1,
        );
      case PlaybackMessage(:final playback):
        return copyWith(seq: message.seq, playback: playback);
      case NowPlayingMessage(:final nowPlaying):
        return copyWith(seq: message.seq, nowPlaying: nowPlaying);
      case QueueMessage(:final version, :final patch):
        return copyWith(
          seq: message.seq,
          queue: _applyPatch(queue.copyWith(version: version), patch),
        );
      case LibraryMessage(:final event):
        return _applyLibrary(event, message.seq);
      case UnknownMessage():
        return copyWith(seq: message.seq);
    }
  }

  DesktopState _applyLibrary(LibraryEvent event, int seq) {
    switch (event) {
      case LoadStarted():
        return copyWith(
          seq: seq,
          library: library.copyWith(
            load: const LoadModel(loading: true, phase: 'libraries', done: 0),
            error: null,
          ),
        );
      case LoadProgress(:final phase, :final done, :final total):
        return copyWith(
          seq: seq,
          library: library.copyWith(
            load: LoadModel(
              loading: true,
              phase: phase,
              done: done,
              total: total,
            ),
          ),
        );
      case LoadFinished(:final ok, :final songs, :final albums, :final error):
        return copyWith(
          seq: seq,
          library: library.copyWith(
            load: const LoadModel(),
            loadedAt: ok ? DateTime.now().toUtc() : library.loadedAt,
            error: ok ? null : error,
            songs: ok ? songs : library.songs,
            albums: ok ? albums : library.albums,
          ),
          libraryRevision: libraryRevision + 1,
        );
      case PlaylistsChanged():
      case FilterChanged():
        return copyWith(seq: seq, libraryRevision: libraryRevision + 1);
      case SongChanged():
      case UnknownLibraryEvent():
        return copyWith(seq: seq);
    }
  }

  static QueueModel _applyPatch(QueueModel q, QueuePatch patch) {
    switch (patch) {
      case QueueReset(:final items, :final current):
        return q.copyWith(items: items, current: current, stale: false);
      case QueueInsert(:final index, :final items, :final current):
        if (index < 0 || index > q.items.length) return q.copyWith(stale: true);
        final next = [...q.items]..insertAll(index, items);
        return q.copyWith(items: next, current: current);
      case QueueRemove(:final index, :final current):
        if (index < 0 || index >= q.items.length) {
          return q.copyWith(stale: true);
        }
        final next = [...q.items]..removeAt(index);
        return q.copyWith(items: next, current: current);
      case QueueMove(:final from, :final to, :final current):
        final n = q.items.length;
        if (from < 0 || from >= n || to < 0 || to >= n) {
          return q.copyWith(stale: true);
        }
        final next = [...q.items];
        next.insert(to, next.removeAt(from));
        return q.copyWith(items: next, current: current);
      case QueueSetCurrent(:final index):
        return q.copyWith(current: index);
      case QueueMeta():
      case UnknownQueuePatch():
        return q.copyWith(stale: true);
    }
  }

  /// This state with a freshly loaded queue (clears [QueueModel.stale]).
  DesktopState withQueue(QueueModel queue) => copyWith(queue: queue);

  static DesktopState parseSnapshot(Object? json) {
    final m = _map(json);
    if (m == null) return const DesktopState();
    return DesktopState(
      seq: _int(m['seq']) ?? 0,
      serverConnected: _bool(m['serverConnected'], or: true),
      playback: PlaybackModel.parse(m['playback']),
      nowPlaying: NowPlaying.parse(m['nowPlaying']),
      queue: QueueModel.parse(m['queue']),
      library: LibraryModel.parse(m['library']),
    );
  }
}

// ---- queue patches ---------------------------------------------------------

sealed class QueuePatch {
  const QueuePatch();

  static QueuePatch parse(Object? json) {
    final m = _map(json);
    final op = _str(m?['op']);
    if (m == null || op == null) return const UnknownQueuePatch('');
    switch (op) {
      case 'reset':
        return QueueReset(
          items: QueueEntry.parseList(m['items']),
          current: _int(m['current']),
        );
      case 'insert':
        final index = _int(m['index']);
        if (index == null) return UnknownQueuePatch(op);
        return QueueInsert(
          index: index,
          items: QueueEntry.parseList(m['items']),
          current: _int(m['current']),
        );
      case 'remove':
        final index = _int(m['index']);
        if (index == null) return UnknownQueuePatch(op);
        return QueueRemove(index: index, current: _int(m['current']));
      case 'move':
        final from = _int(m['from']);
        final to = _int(m['to']);
        if (from == null || to == null) return UnknownQueuePatch(op);
        return QueueMove(from: from, to: to, current: _int(m['current']));
      case 'current':
        return QueueSetCurrent(_int(m['index']));
      case 'meta':
        return const QueueMeta();
      default:
        return UnknownQueuePatch(op);
    }
  }
}

class QueueReset extends QueuePatch {
  const QueueReset({required this.items, this.current});
  final List<QueueEntry> items;
  final int? current;
}

class QueueInsert extends QueuePatch {
  const QueueInsert({required this.index, required this.items, this.current});
  final int index;
  final List<QueueEntry> items;
  final int? current;
}

class QueueRemove extends QueuePatch {
  const QueueRemove({required this.index, this.current});
  final int index;
  final int? current;
}

class QueueMove extends QueuePatch {
  const QueueMove({required this.from, required this.to, this.current});
  final int from;
  final int to;
  final int? current;
}

class QueueSetCurrent extends QueuePatch {
  const QueueSetCurrent(this.index);
  final int? index;
}

class QueueMeta extends QueuePatch {
  const QueueMeta();
}

class UnknownQueuePatch extends QueuePatch {
  const UnknownQueuePatch(this.op);
  final String op;
}

// ---- library events --------------------------------------------------------

sealed class LibraryEvent {
  const LibraryEvent();

  static LibraryEvent parse(Object? json) {
    final m = _map(json);
    final type = _str(m?['type']);
    if (m == null || type == null) return const UnknownLibraryEvent('');
    switch (type) {
      case 'loadStarted':
        return const LoadStarted();
      case 'loadProgress':
        return LoadProgress(
          phase: _str(m['phase']),
          done: _int(m['done']),
          total: _int(m['total']),
        );
      case 'loadFinished':
        return LoadFinished(
          ok: _bool(m['ok']),
          songs: _int(m['songs']) ?? 0,
          albums: _int(m['albums']) ?? 0,
          error: _str(m['error']),
        );
      case 'playlistsChanged':
        return const PlaylistsChanged();
      case 'songChanged':
        return SongChanged(_str(m['id']) ?? '');
      case 'filterChanged':
        return const FilterChanged();
      default:
        return UnknownLibraryEvent(type);
    }
  }
}

class LoadStarted extends LibraryEvent {
  const LoadStarted();
}

class LoadProgress extends LibraryEvent {
  const LoadProgress({this.phase, this.done, this.total});
  final String? phase;
  final int? done;
  final int? total;
}

class LoadFinished extends LibraryEvent {
  const LoadFinished({
    required this.ok,
    required this.songs,
    required this.albums,
    this.error,
  });
  final bool ok;
  final int songs;
  final int albums;
  final String? error;
}

class PlaylistsChanged extends LibraryEvent {
  const PlaylistsChanged();
}

class SongChanged extends LibraryEvent {
  const SongChanged(this.id);
  final String id;
}

class FilterChanged extends LibraryEvent {
  const FilterChanged();
}

class UnknownLibraryEvent extends LibraryEvent {
  const UnknownLibraryEvent(this.type);
  final String type;
}

// ---- messages --------------------------------------------------------------

/// One JSON text frame of the events socket: `{seq, type, data}`.
sealed class WsMessage {
  const WsMessage(this.seq);
  final int seq;

  /// Parses a frame. Returns null when it is not a JSON object with an
  /// integer `seq` and a string `type`. An unknown `type` gives an
  /// [UnknownMessage] so the caller can still record the sequence number.
  static WsMessage? parse(String text) {
    final Object? json;
    try {
      json = jsonDecode(text);
    } on FormatException {
      return null;
    }
    final m = _map(json);
    final seq = _int(m?['seq']);
    final type = _str(m?['type']);
    if (m == null || seq == null || type == null) return null;
    final data = m['data'];
    switch (type) {
      case 'snapshot':
        return SnapshotMessage(seq, DesktopState.parseSnapshot(data));
      case 'playback':
        return PlaybackMessage(seq, PlaybackModel.parse(data));
      case 'nowPlaying':
        return NowPlayingMessage(seq, NowPlaying.parse(data));
      case 'queue':
        final d = _map(data);
        return QueueMessage(
          seq,
          _int(d?['version']) ?? 0,
          QueuePatch.parse(d?['patch']),
        );
      case 'library':
        return LibraryMessage(seq, LibraryEvent.parse(data));
      default:
        return UnknownMessage(seq, type);
    }
  }
}

class SnapshotMessage extends WsMessage {
  const SnapshotMessage(super.seq, this.state);
  final DesktopState state;
}

class PlaybackMessage extends WsMessage {
  const PlaybackMessage(super.seq, this.playback);
  final PlaybackModel playback;
}

class NowPlayingMessage extends WsMessage {
  const NowPlayingMessage(super.seq, this.nowPlaying);
  final NowPlaying nowPlaying;
}

class QueueMessage extends WsMessage {
  const QueueMessage(super.seq, this.version, this.patch);
  final int version;
  final QueuePatch patch;
}

class LibraryMessage extends WsMessage {
  const LibraryMessage(super.seq, this.event);
  final LibraryEvent event;
}

class UnknownMessage extends WsMessage {
  const UnknownMessage(super.seq, this.type);
  final String type;
}
