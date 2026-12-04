import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/data/remote/events.dart';

import 'support/fakes.dart';

DesktopState applyAll(
  DesktopState state,
  Iterable<Map<String, Object?>> frames,
) {
  for (final frame in frames) {
    final message = WsMessage.parse(jsonEncode(frame));
    expect(message, isNotNull, reason: '$frame');
    state = state.apply(message!);
  }
  return state;
}

Map<String, Object?> queueFrame(
  int seq,
  int version,
  Map<String, Object?> patch,
) => {
  'seq': seq,
  'type': 'queue',
  'data': {'version': version, 'patch': patch},
};

void main() {
  late DesktopState base;

  setUp(() {
    base = applyAll(const DesktopState(), [snapshotFrame(10)]);
  });

  test('a snapshot sets everything', () {
    expect(base.seq, 10);
    expect(base.track?.title, 'Dawn Chorus');
    expect(base.nowPlaying.coverId, 'cv-s1');
    expect(base.playback.playing, isTrue);
    expect(base.playback.volume, 40);
    expect(base.playback.position.positionMs, 5000);
    expect(base.queue.items.map((e) => e.title), [
      'Dawn Chorus',
      'Morning Static',
      'Headwind',
    ]);
    expect(base.queue.current, 0);
    expect(base.library.songs, 3);
  });

  test('playback and nowPlaying events replace their slices', () {
    final next = applyAll(base, [
      {
        'seq': 11,
        'type': 'playback',
        'data': {
          'buffering': false,
          'output': <String, Object?>{},
          'position': {'positionMs': 0, 'atUnixMs': 5, 'rate': 0.0},
          'repeat': 'all',
          'shuffle': true,
          'status': 'paused',
          'volume': 70,
        },
      },
      {
        'seq': 12,
        'type': 'nowPlaying',
        'data': {
          'coverId': 'cv-s2',
          'song': songJson('s2', 'Morning Static', loved: true),
        },
      },
    ]);
    expect(next.seq, 12);
    expect(next.playback.status, 'paused');
    expect(next.playback.playing, isFalse);
    expect(next.playback.shuffle, isTrue);
    expect(next.playback.repeat, 'all');
    expect(next.playback.volume, 70);
    expect(next.track?.title, 'Morning Static');
    expect(next.track?.loved, isTrue);
  });

  group('queue patches', () {
    test('insert, remove, move and current', () {
      var s = applyAll(base, [
        queueFrame(11, 4, {
          'op': 'insert',
          'index': 1,
          'current': 0,
          'items': [queueItemJson(9, 'x', 'Inserted')],
        }),
      ]);
      expect(s.queue.items.map((e) => e.title), [
        'Dawn Chorus',
        'Inserted',
        'Morning Static',
        'Headwind',
      ]);
      expect(s.queue.version, 4);

      s = applyAll(s, [
        queueFrame(12, 5, {'op': 'move', 'from': 3, 'to': 0, 'current': 1}),
      ]);
      expect(s.queue.items.first.title, 'Headwind');
      expect(s.queue.current, 1);

      s = applyAll(s, [
        queueFrame(13, 6, {'op': 'remove', 'index': 0, 'current': 0}),
        queueFrame(14, 7, {'op': 'current', 'index': 2}),
      ]);
      expect(s.queue.items.length, 3);
      expect(s.queue.current, 2);
      expect(s.queue.stale, isFalse);
    });

    test('reset replaces the whole queue', () {
      final s = applyAll(base, [
        queueFrame(11, 8, {
          'op': 'reset',
          'current': null,
          'items': [queueItemJson(1, 'z', 'Only')],
        }),
      ]);
      expect(s.queue.items.single.title, 'Only');
      expect(s.queue.current, isNull);
    });

    test('meta, unknown ops and bad indexes mark the queue stale', () {
      for (final patch in [
        {'op': 'meta'},
        {'op': 'teleport', 'x': 1},
        {'op': 'remove', 'index': 99},
        {'op': 'move', 'from': 0, 'to': 99},
        {'op': 'insert', 'index': 99, 'items': <Object?>[]},
      ]) {
        final s = applyAll(base, [queueFrame(11, 4, patch)]);
        expect(s.queue.stale, isTrue, reason: '$patch');
        expect(s.queue.items.length, 3, reason: 'items are left alone');
        expect(s.seq, 11);
      }
    });

    test('a freshly loaded queue clears the stale flag', () {
      var s = applyAll(base, [
        queueFrame(11, 4, {'op': 'meta'}),
      ]);
      s = s.withQueue(
        QueueModel.parse({
          'version': 9,
          'items': [queueItemJson(1, 'a', 'A')],
        }),
      );
      expect(s.queue.stale, isFalse);
      expect(s.queue.version, 9);
    });
  });

  group('library events', () {
    test('load progress, finish and playlist changes', () {
      final loadedAt = base.library.loadedAt;
      var s = applyAll(base, [
        {
          'seq': 11,
          'type': 'library',
          'data': {'type': 'loadStarted'},
        },
        {
          'seq': 12,
          'type': 'library',
          'data': {
            'type': 'loadProgress',
            'phase': 'songs',
            'done': 5,
            'total': 50,
          },
        },
      ]);
      expect(s.library.load.loading, isTrue);
      expect(s.library.load.phase, 'songs');
      expect(s.library.load.done, 5);
      expect(s.library.load.total, 50);
      expect(s.library.loadedAt, loadedAt, reason: 'kept during a reload');
      final before = s.libraryRevision;
      s = applyAll(s, [
        {
          'seq': 13,
          'type': 'library',
          'data': {
            'type': 'loadFinished',
            'ok': true,
            'songs': 30,
            'albums': 6,
            'error': null,
          },
        },
        {
          'seq': 14,
          'type': 'library',
          'data': {'type': 'playlistsChanged'},
        },
      ]);
      expect(s.library.load.loading, isFalse);
      expect(s.library.songs, 30);
      expect(s.library.albums, 6);
      expect(s.library.loadedAt, isNotNull);
      expect(s.library.error, isNull);
      expect(s.libraryRevision, before + 2);
    });

    test('a failed load keeps the last load time and records the error', () {
      final loadedAt = base.library.loadedAt;
      final before = base.libraryRevision;
      final s = applyAll(base, [
        {
          'seq': 11,
          'type': 'library',
          'data': {
            'type': 'loadFinished',
            'ok': false,
            'songs': 0,
            'albums': 0,
            'error': 'search3 failed',
          },
        },
      ]);
      expect(s.library.loadedAt, loadedAt);
      expect(s.library.error, 'search3 failed');
      expect(s.library.songs, 3, reason: 'counts are kept');
      expect(s.libraryRevision, before + 1);
    });

    test('a snapshot without loadedAt is not loaded', () {
      final s = applyAll(const DesktopState(), [
        snapshotFrame(10, libraryLoaded: false, libraryLoading: true),
      ]);
      expect(s.library.loaded, isFalse);
      expect(s.library.load.loading, isTrue);
      expect(s.library.load.done, 5);
      expect(s.library.loadedAt, isNull);
    });
  });

  group('unknown values are ignored, never fatal', () {
    test('unknown message type only advances seq', () {
      final s = applyAll(base, [
        {
          'seq': 20,
          'type': 'hologram',
          'data': {'a': 1},
        },
      ]);
      expect(s.seq, 20);
      expect(s.track?.title, 'Dawn Chorus');
      expect(s.playback.volume, 40);
    });

    test('unknown library event type', () {
      final s = applyAll(base, [
        {
          'seq': 21,
          'type': 'library',
          'data': {'type': 'rebuilt'},
        },
      ]);
      expect(s.seq, 21);
    });

    test('unknown status and repeat strings are kept, treated as quiet', () {
      final s = applyAll(base, [
        {
          'seq': 22,
          'type': 'playback',
          'data': {
            'buffering': false,
            'output': <String, Object?>{},
            'position': {'positionMs': 1, 'atUnixMs': 1, 'rate': 1.0},
            'repeat': 'shuffle-all',
            'shuffle': false,
            'status': 'warming-up',
            'volume': 10,
          },
        },
      ]);
      expect(s.playback.status, 'warming-up');
      expect(s.playback.playing, isFalse);
      expect(s.playback.repeat, 'shuffle-all');
    });

    test('unknown load status in a snapshot is idle', () {
      final frame = snapshotFrame(30);
      ((frame['data']! as Map)['library']! as Map)['load'] = {
        'status': 'hibernating',
      };
      final s = applyAll(const DesktopState(), [frame]);
      expect(s.library.load.loading, isFalse);
      expect(s.library.loaded, isTrue);
    });

    test('malformed frames parse to null', () {
      expect(WsMessage.parse('not json'), isNull);
      expect(WsMessage.parse('[]'), isNull);
      expect(WsMessage.parse('{"type":"playback"}'), isNull);
      expect(WsMessage.parse('{"seq":1}'), isNull);
    });

    test('missing optional parts do not throw', () {
      final s = applyAll(const DesktopState(), [
        {'seq': 1, 'type': 'snapshot', 'data': <String, Object?>{}},
        {'seq': 2, 'type': 'queue', 'data': <String, Object?>{}},
        {'seq': 3, 'type': 'nowPlaying', 'data': null},
      ]);
      expect(s.seq, 3);
      expect(s.track, isNull);
    });
  });
}
