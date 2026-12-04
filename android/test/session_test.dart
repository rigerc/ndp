import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/data/pairing/pairing_payload.dart';
import 'package:ndp_remote/data/store/desktop_record.dart';
import 'package:ndp_remote/data/store/desktop_store.dart';
import 'package:ndp_remote/state/session.dart';

import 'support/fakes.dart';

class Rig {
  Rig({List<DesktopRecord>? stored, String? active}) {
    store = MemoryDesktopStore(stored ?? [record()], active);
    container = ProviderContainer(
      overrides: [
        desktopStoreProvider.overrideWithValue(store),
        eventSocketFactoryProvider.overrideWithValue(sockets.call),
        remoteApiFactoryProvider.overrideWithValue((desktop, address) => api),
        networkWatcherProvider.overrideWithValue(network),
        reconnectDelayProvider.overrideWithValue(
          (attempt) => const Duration(milliseconds: 20),
        ),
      ],
    );
    container.listen(sessionProvider, (_, _) {});
  }

  final sockets = FakeSocketFactory();
  final api = FakeRemoteApi();
  final network = FakeNetwork();
  late final MemoryDesktopStore store;
  late final ProviderContainer container;

  Session get session => container.read(sessionProvider);
  SessionController get controller => container.read(sessionProvider.notifier);

  Future<void> until(bool Function() test, [String what = 'condition']) async {
    final end = DateTime.now().add(const Duration(seconds: 3));
    while (!test()) {
      if (DateTime.now().isAfter(end)) {
        fail('timed out waiting for $what (status ${session.status})');
      }
      await Future<void>.delayed(const Duration(milliseconds: 5));
    }
  }

  void dispose() => container.dispose();
}

void main() {
  test('connects to the stored desktop and applies the snapshot', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    expect(rig.session.status, LinkStatus.none);
    await rig.controller.start();
    await rig.until(() => rig.session.status == LinkStatus.connected);
    expect(rig.sockets.attempts.single.since, isNull);
    expect(
      rig.sockets.attempts.single.address,
      const HostPort('10.0.2.2', 47290),
    );

    rig.sockets.sockets.single.send(snapshotFrame(10));
    await rig.until(() => rig.session.data != null);
    expect(rig.session.data!.track!.title, 'Dawn Chorus');
    expect(rig.session.data!.seq, 10);
  });

  test('without a pairing it stays idle', () async {
    final rig = Rig(stored: []);
    addTearDown(rig.dispose);
    await rig.controller.start();
    expect(rig.session.status, LinkStatus.none);
    expect(rig.session.loaded, isTrue);
    expect(rig.sockets.attempts, isEmpty);
  });

  test('reconnects with the last seen seq after a drop', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    rig.sockets.sockets.first
      ..send(snapshotFrame(10))
      ..send({
        'seq': 14,
        'type': 'library',
        'data': {'type': 'playlistsChanged'},
      });
    await rig.until(() => rig.session.data?.seq == 14);

    await rig.sockets.sockets.first.serverClose();
    await rig.until(() => rig.sockets.attempts.length == 2, 'second attempt');
    expect(rig.sockets.attempts[1].since, 14);

    // Replayed events are applied on top, without a snapshot.
    await rig.until(() => rig.sockets.sockets.length == 2);
    rig.sockets.sockets[1].send({
      'seq': 17,
      'type': 'queue',
      'data': {
        'version': 5,
        'patch': {'op': 'current', 'index': 2},
      },
    });
    await rig.until(() => rig.session.data?.seq == 17);
    expect(rig.session.data!.queue.current, 2);
    expect(rig.session.data!.track!.title, 'Dawn Chorus', reason: 'state kept');
    expect(rig.session.status, LinkStatus.connected);
  });

  test('a fresh snapshot after a gap replaces the state and the seq', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    rig.sockets.sockets.first.send(snapshotFrame(50));
    await rig.until(() => rig.session.data?.seq == 50);
    await rig.sockets.sockets.first.serverClose();
    await rig.until(() => rig.sockets.sockets.length == 2);
    // The desktop restarted: its sequence numbers start again.
    rig.sockets.sockets[1].send(snapshotFrame(3, volume: 10));
    await rig.until(() => rig.session.data?.seq == 3);
    expect(rig.session.data!.playback.volume, 10);
  });

  test('goes offline and retries with back-off while unreachable', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    rig.sockets.unreachable = true;
    await rig.controller.start();
    await rig.until(() => rig.session.status == LinkStatus.offline);
    await rig.until(() => rig.sockets.attempts.length >= 3, 'retries');
    expect(rig.session.attempt, greaterThanOrEqualTo(1));

    rig.sockets.unreachable = false;
    await rig.until(() => rig.session.status == LinkStatus.connected);
  });

  test('tries every known address', () async {
    final rig = Rig(
      stored: [
        DesktopRecord(
          id: 'd',
          name: 'D',
          token: 't',
          fingerprint: fingerprint,
          addresses: const [HostPort('1.1.1.1', 1), HostPort('2.2.2.2', 2)],
        ),
      ],
    );
    addTearDown(rig.dispose);
    rig.sockets.unreachable = true;
    await rig.controller.start();
    await rig.until(() => rig.sockets.attempts.length >= 2);
    expect(rig.sockets.attempts[0].address, const HostPort('1.1.1.1', 1));
    expect(rig.sockets.attempts[1].address, const HostPort('2.2.2.2', 2));
  });

  test('close code 4401 forgets the pairing', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    await rig.sockets.sockets.first.serverClose(closeCodeRevoked);
    await rig.until(() => rig.session.status == LinkStatus.revoked);
    expect(await rig.store.load(), isEmpty);
    expect(rig.session.desktops, isEmpty);
    expect(rig.session.desktop?.name, 'Studio desktop', reason: 'to name it');
    final attempts = rig.sockets.attempts.length;
    await Future<void>.delayed(const Duration(milliseconds: 100));
    expect(rig.sockets.attempts.length, attempts, reason: 'no more retries');
  });

  test('a 401 on connect also forgets the pairing', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    rig.sockets.rejectToken = true;
    await rig.controller.start();
    await rig.until(() => rig.session.status == LinkStatus.revoked);
    expect(await rig.store.load(), isEmpty);
  });

  test('a network change drops the socket and reconnects with since', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    rig.sockets.sockets.first.send(snapshotFrame(21));
    await rig.until(() => rig.session.data?.seq == 21);

    rig.network.controller.add(null);
    await rig.until(() => rig.sockets.sockets.length == 2, 'new socket');
    expect(rig.sockets.sockets.first.closed, isTrue);
    expect(rig.sockets.attempts.last.since, 21);
  });

  test('stale queue events trigger a reload through the API', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    rig.sockets.sockets.first
      ..send(snapshotFrame(1))
      ..send({
        'seq': 2,
        'type': 'queue',
        'data': {
          'version': 4,
          'patch': {'op': 'meta'},
        },
      });
    await rig.until(() => rig.session.data?.queue.version == 9, 'queue reload');
    expect(rig.session.data!.queue.stale, isFalse);
  });

  test('unknown frames and garbage do not break the link', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    rig.sockets.sockets.first
      ..send(snapshotFrame(1))
      ..sendRaw('}{')
      ..send({'seq': 2, 'type': 'quantum', 'data': {}});
    await rig.until(() => rig.session.data?.seq == 2);
    expect(rig.session.status, LinkStatus.connected);
  });

  test('switching and forgetting desktops', () async {
    final rig = Rig(
      stored: [
        record(),
        record(id: 'desk2', name: 'Living room'),
      ],
    );
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.session.status == LinkStatus.connected);
    expect(rig.session.desktop!.id, 'desk1');

    await rig.controller.switchTo('desk2');
    expect(rig.session.desktop!.id, 'desk2');
    expect(rig.session.data, isNull, reason: 'no stale state of the other');
    await rig.until(() => rig.sockets.sockets.length == 2);
    expect(rig.sockets.attempts.last.since, isNull);

    await rig.controller.forget('desk2');
    expect(rig.session.desktop!.id, 'desk1');
    await rig.controller.forget('desk1');
    expect(rig.session.status, LinkStatus.none);
    expect(await rig.store.load(), isEmpty);
  });

  test('the optimistic love shows at once', () async {
    final rig = Rig();
    addTearDown(rig.dispose);
    await rig.controller.start();
    await rig.until(() => rig.sockets.sockets.length == 1);
    rig.sockets.sockets.first.send(snapshotFrame(1));
    await rig.until(() => rig.session.data != null);
    rig.controller.markLoved('s1', true);
    expect(rig.session.data!.track!.loved, isTrue);
    rig.controller.markLoved('other', false);
    expect(rig.session.data!.track!.loved, isTrue);
  });

  test('reconnectDelay backs off to 15 seconds', () {
    expect(
      [for (var i = 1; i <= 7; i++) reconnectDelay(i).inSeconds],
      [1, 2, 4, 8, 15, 15, 15],
    );
    expect(reconnectDelay(0), Duration.zero);
  });
}
