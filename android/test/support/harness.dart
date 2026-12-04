import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/data/discovery/discovery.dart';
import 'package:ndp_remote/data/store/desktop_record.dart';
import 'package:ndp_remote/data/store/desktop_store.dart';
import 'package:ndp_remote/media/media_bridge.dart';
import 'package:ndp_remote/state/cover_cache.dart';
import 'package:ndp_remote/state/pairing_providers.dart';
import 'package:ndp_remote/state/session.dart';
import 'package:ndp_remote/ui/app.dart';

import 'fakes.dart';

/// The whole app against fakes: a socket the test drives, a fake API, a
/// memory store and a fake pairing service.
class Harness {
  Harness({
    List<DesktopRecord>? stored,
    List<DiscoveredDesktop> discovered = const [],
    bool discoveryFails = false,
    this.nowMs = 1000000,
    QrScannerBuilder? scanner,
  }) : store = MemoryDesktopStore(stored ?? []),
       discovery = FakeDiscovery(discovered, fail: discoveryFails) {
    overrides = [
      desktopStoreProvider.overrideWithValue(store),
      eventSocketFactoryProvider.overrideWithValue(sockets.call),
      remoteApiFactoryProvider.overrideWithValue((desktop, address) => api),
      networkWatcherProvider.overrideWithValue(network),
      pairingServiceProvider.overrideWithValue(pairing),
      discoveryServiceProvider.overrideWithValue(discovery),
      mediaSessionProvider.overrideWithValue(media),
      nowMsProvider.overrideWithValue(() => nowMs),
      reconnectDelayProvider.overrideWithValue(
        (_) => const Duration(milliseconds: 20),
      ),
      // Covers are drawn as placeholders: no bytes, no disk.
      coverCacheProvider.overrideWithValue(
        CoverCache((_, _) async => throw StateError('none')),
      ),
      if (scanner != null) qrScannerBuilderProvider.overrideWithValue(scanner),
    ];
  }

  final MemoryDesktopStore store;
  final sockets = FakeSocketFactory();
  final api = FakeRemoteApi();
  final network = FakeNetwork();
  final pairing = FakePairingService();
  final FakeDiscovery discovery;
  final media = NoopMediaSession();
  int nowMs;
  late final List<Override> overrides;

  late ProviderContainer container;
  Session get session => container.read(sessionProvider);

  Future<void> pump(WidgetTester tester) async {
    tester.view.physicalSize = const Size(412 * 2.625, 892 * 2.625);
    tester.view.devicePixelRatio = 2.625;
    addTearDown(tester.view.reset);
    container = ProviderContainer(overrides: overrides);
    addTearDown(container.dispose);
    await tester.pumpWidget(
      UncontrolledProviderScope(container: container, child: const RemoteApp()),
    );
    addTearDown(() async {
      await tester.pumpWidget(const SizedBox());
    });
    await settle(tester);
  }

  /// Pumps a few frames (the app has periodic timers, so no pumpAndSettle).
  Future<void> settle(WidgetTester tester, [int frames = 8]) async {
    for (var i = 0; i < frames; i++) {
      await tester.pump(const Duration(milliseconds: 50));
    }
  }

  /// Connects: waits for the socket and sends the snapshot.
  Future<void> connect(
    WidgetTester tester, {
    Map<String, Object?>? snapshot,
  }) async {
    for (var i = 0; i < 50 && sockets.sockets.isEmpty; i++) {
      await tester.pump(const Duration(milliseconds: 20));
    }
    expect(sockets.sockets, isNotEmpty, reason: 'socket opened');
    sockets.sockets.last.send(snapshot ?? snapshotFrame(10));
    await settle(tester);
  }
}
