import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/data/discovery/discovery.dart';
import 'package:ndp_remote/data/pairing/pairing_payload.dart';
import 'package:ndp_remote/data/pairing/pairing_service.dart';
import 'package:ndp_remote/state/session.dart';
import 'package:ndp_remote/ui/theme.dart';
import 'package:ndp_remote/ui/widgets/wave_seek_bar.dart';

import 'support/fakes.dart';
import 'support/harness.dart';

Future<void> tapTab(WidgetTester tester, String label) async {
  await tester.tap(
    find.descendant(of: find.byType(NavigationBar), matching: find.text(label)),
  );
  await tester.pump(const Duration(milliseconds: 100));
  await tester.pump(const Duration(milliseconds: 400));
}

void main() {
  group('Now playing', () {
    testWidgets('shows the desktop in the header and the playing song', (
      tester,
    ) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);

      expect(find.text('Connected to'), findsOneWidget);
      expect(find.text('Studio desktop'), findsOneWidget);
      final dot = tester.widget<Container>(
        find.byKey(const ValueKey('status-dot')),
      );
      expect((dot.decoration! as BoxDecoration).color, SegueColors.green);

      expect(find.text('Dawn Chorus'), findsWidgets);
      expect(find.text('Nina Example · First Light'), findsOneWidget);
      expect(find.byTooltip('Pause'), findsOneWidget);
      expect(find.text('Desktop volume'), findsOneWidget);
      // 5 s of the 200 s song at the anchor (now == atUnixMs + 0).
      expect(find.text('0:05'), findsOneWidget);
      expect(find.text('3:20'), findsOneWidget);
    });

    testWidgets('the seek bar moves on its own between events', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      expect(find.text('0:05'), findsOneWidget);
      h.nowMs += 30000;
      await tester.pump(const Duration(milliseconds: 300));
      expect(find.text('0:35'), findsOneWidget);
    });

    testWidgets('transport buttons send commands', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);

      await tester.tap(find.byTooltip('Pause'));
      await tester.tap(find.byTooltip('Next track'));
      await tester.tap(find.byTooltip('Previous track'));
      await tester.tap(find.byTooltip('Shuffle'));
      await tester.tap(find.byTooltip('Repeat: off'));
      await tester.tap(find.byTooltip('Love track'));
      await tester.pump();
      expect(h.api.calls, [
        'pause',
        'next',
        'previous',
        'mode shuffle=true repeat=null',
        'mode shuffle=null repeat=all',
        'love s1 true',
      ]);
      expect(
        find.byTooltip('Remove love'),
        findsOneWidget,
        reason: 'optimistic',
      );
    });

    testWidgets('tapping the waveform seeks', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      final rect = tester.getRect(find.byType(WaveSeekBar));
      // The bar is the top 43 px of the widget; the times are below it.
      await tester.tapAt(Offset(rect.left + rect.width / 2, rect.top + 20));
      await tester.pump();
      expect(h.api.calls.single, matches(RegExp(r'^seek 1\d{5}$')));
    });

    testWidgets('the volume slider sets the desktop volume', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      final slider = find.byKey(const ValueKey('volume'));
      await tester.drag(slider, const Offset(60, 0));
      await tester.pump();
      expect(h.api.calls, isNotEmpty);
      expect(h.api.calls.last, startsWith('volume '));
      final value = int.parse(h.api.calls.last.split(' ').last);
      expect(value, greaterThan(40));
    });

    testWidgets('queue panel: tap jumps, swipe removes', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);

      await tester.ensureVisible(find.byKey(const ValueKey('panel-queue')));
      await tester.tap(find.byKey(const ValueKey('panel-queue')));
      await h.settle(tester);
      expect(find.text('Up next'), findsOneWidget);
      expect(find.text('Morning Static'), findsOneWidget);
      expect(find.text('Headwind'), findsOneWidget);

      await tester.drag(find.byType(ListView).first, const Offset(0, -500));
      await h.settle(tester);
      await tester.tap(find.text('Headwind'));
      await tester.pump();
      expect(h.api.calls.last, 'jump 2');

      await tester.drag(find.text('Morning Static'), const Offset(-500, 0));
      await h.settle(tester);
      expect(h.api.calls.last, 'remove 1');
    });

    testWidgets('queue panel: dragging the handle reorders', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tester.ensureVisible(find.byKey(const ValueKey('panel-queue')));
      await tester.tap(find.byKey(const ValueKey('panel-queue')));
      await h.settle(tester);
      await tester.ensureVisible(find.text('Dawn Chorus').last);
      final handles = find.byIcon(Icons.drag_handle);
      expect(handles, findsNWidgets(3));
      final gesture = await tester.startGesture(
        tester.getCenter(handles.first),
      );
      await tester.pump(const Duration(milliseconds: 100));
      await gesture.moveBy(const Offset(0, 130));
      await tester.pump(const Duration(milliseconds: 100));
      await gesture.moveBy(const Offset(0, 40));
      await tester.pump(const Duration(milliseconds: 100));
      await gesture.up();
      await h.settle(tester);
      expect(h.api.calls.single, startsWith('move 0 '));
    });

    testWidgets('lyrics panel highlights the current synced line', (
      tester,
    ) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tester.ensureVisible(find.byKey(const ValueKey('panel-lyrics')));
      await tester.tap(find.byKey(const ValueKey('panel-lyrics')));
      await h.settle(tester, 12);
      TextStyle? style(String text) =>
          tester.widget<Text>(find.text(text)).style;
      expect(find.text('First line'), findsOneWidget);
      // Position is 5 s: the line that began at 4 s is the current one.
      expect(style('Second line')!.fontWeight, FontWeight.w700);
      expect(style('First line')!.fontWeight, FontWeight.w400);
      expect(style('Third line')!.fontWeight, FontWeight.w400);

      h.nowMs += 70000; // now past 60 s
      await tester.pump(const Duration(milliseconds: 300));
      await tester.pump(const Duration(milliseconds: 300));
      expect(style('Third line')!.fontWeight, FontWeight.w700);
    });

    testWidgets('shows the reconnecting state and recovers', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      h.sockets.unreachable = true;
      await h.sockets.sockets.last.serverClose();
      await h.settle(tester, 6);
      expect(find.text('Offline'), findsOneWidget);
      // The last known state stays on screen.
      expect(find.text('Dawn Chorus'), findsWidgets);

      h.sockets.unreachable = false;
      await h.settle(tester, 10);
      expect(find.text('Connected to'), findsOneWidget);
      expect(h.sockets.attempts.last.since, 10);
    });

    testWidgets('a removed phone is told so', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await h.sockets.sockets.last.serverClose(closeCodeRevoked);
      await h.settle(tester);
      expect(find.text('Studio desktop removed this phone'), findsOneWidget);
      expect(find.text('Add a desktop'), findsOneWidget);
    });
  });

  group('Library', () {
    testWidgets('lists playlists and recently added albums', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tapTab(tester, 'Library');
      await h.settle(tester);

      expect(find.text('Search desktop library'), findsOneWidget);
      expect(find.byKey(const ValueKey('library-loaded')), findsOneWidget);
      expect(find.text('Playlists'), findsWidgets);
      expect(find.text('Road Trip'), findsOneWidget);
      expect(find.text('Recently added'), findsOneWidget);
      expect(find.text('First Light'), findsOneWidget);
      // The mini player sits above the nav bar.
      expect(find.byKey(const ValueKey('mini-player-toggle')), findsOneWidget);
      expect(find.text('On Studio desktop'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('mini-player-toggle')));
      expect(h.api.calls.last, 'pause');
      await tester.tap(find.byKey(const ValueKey('mini-player-open')));
      await tester.pump(const Duration(milliseconds: 500));
      expect(find.text('Desktop volume'), findsOneWidget);
    });

    testWidgets('a library still loading shows progress and fills in later', (
      tester,
    ) async {
      final h = Harness(stored: [record()]);
      h.api.libraryNotLoaded = true;
      await h.pump(tester);
      await h.connect(
        tester,
        snapshot: snapshotFrame(10, libraryLoaded: false, libraryLoading: true),
      );
      await tapTab(tester, 'Library');
      await h.settle(tester);

      expect(find.text('Loading… 5 of 50'), findsOneWidget);
      expect(find.text('Library not loaded'), findsWidgets);
      expect(find.text('Road Trip'), findsNothing);

      h.api.libraryNotLoaded = false;
      h.sockets.sockets.last.send({
        'seq': 11,
        'type': 'library',
        'data': {'type': 'loadFinished', 'ok': true, 'songs': 3, 'albums': 2},
      });
      await h.settle(tester);

      expect(find.byKey(const ValueKey('library-loaded')), findsOneWidget);
      expect(find.text('Road Trip'), findsOneWidget);
    });

    testWidgets('Albums and Artists tabs', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tapTab(tester, 'Library');
      await tester.tap(find.byKey(const ValueKey('tab-albums')));
      await h.settle(tester);
      expect(find.text('Second Wind'), findsOneWidget);
      expect(find.text('First Light'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('tab-artists')));
      await h.settle(tester);
      expect(find.text('Nina Example'), findsOneWidget);
      expect(find.text('2 albums'), findsOneWidget);
    });

    testWidgets('an album: play, play next, add to queue, play a track', (
      tester,
    ) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tapTab(tester, 'Library');
      await tester.tap(find.text('First Light'));
      await tester.pump(const Duration(milliseconds: 100));
      await h.settle(tester);

      expect(find.text('Dawn Chorus'), findsWidgets);
      await tester.tap(find.byKey(const ValueKey('action-play')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('action-next')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('action-add')));
      await tester.pump();
      await tester.tap(find.text('Morning Static'));
      await tester.pump();
      expect(h.api.calls, [
        'replace {"type":"album","id":"al1"} @0',
        'add {"type":"album","id":"al1"} next=true',
        'add {"type":"album","id":"al1"} next=false',
        'replace {"type":"album","id":"al1"} @1',
      ]);
    });

    testWidgets('a smart playlist shows its rules, read only', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tapTab(tester, 'Library');
      await tester.tap(find.text('Recent Loves'));
      await tester.pump(const Duration(milliseconds: 100));
      await h.settle(tester);

      expect(find.text('Smart playlist · 0 songs · 0:00'), findsOneWidget);
      expect(find.text('Match all of'), findsOneWidget);
      expect(find.text('Title contains love'), findsOneWidget);
      expect(find.text('Match any of'), findsOneWidget);
      expect(find.text('Rating is greater than 3'), findsOneWidget);
      expect(find.text('Dateadded is in the last (days) 30'), findsOneWidget);
      expect(find.text('Sort: title'), findsOneWidget);
      // Nested rows are indented further than the top group.
      final top = tester.getTopLeft(find.text('Match all of')).dx;
      final nested = tester.getTopLeft(find.text('Match any of')).dx;
      final deepest = tester
          .getTopLeft(find.text('Rating is greater than 3'))
          .dx;
      expect(nested, greaterThan(top));
      expect(deepest, greaterThan(nested));

      await tester.tap(find.byKey(const ValueKey('action-play')));
      await tester.pump();
      expect(h.api.calls.last, 'replace {"type":"smartPlaylist","id":"p2"} @0');
    });

    testWidgets('an artist page lists albums', (tester) async {
      final h = Harness(stored: [record()]);
      await h.pump(tester);
      await h.connect(tester);
      await tapTab(tester, 'Library');
      await tester.tap(find.byKey(const ValueKey('tab-artists')));
      await h.settle(tester);
      await tester.tap(find.text('Nina Example'));
      await tester.pump(const Duration(milliseconds: 100));
      await h.settle(tester);
      expect(find.text('Albums'), findsOneWidget);
      expect(find.text('Second Wind'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('action-next')));
      await tester.pump();
      expect(h.api.calls.last, 'add {"type":"artist","id":"ar1"} next=true');
    });
  });

  group('Devices and pairing', () {
    testWidgets('with nothing paired the app opens on Add a desktop', (
      tester,
    ) async {
      final h = Harness();
      await h.pump(tester);
      expect(find.text('Add a desktop'), findsWidgets);
      expect(find.text('Scan QR code'), findsOneWidget);
      expect(find.text('Enter pairing code'), findsOneWidget);
      expect(find.text('No desktop'), findsOneWidget);
      await tapTab(tester, 'Now playing');
      expect(find.text('No desktop paired'), findsOneWidget);
    });

    testWidgets('On this network lists desktops from mDNS', (tester) async {
      final h = Harness(
        discovered: [
          DiscoveredDesktop(
            name: 'Living room PC',
            addresses: const [HostPort('192.168.1.5', 47290)],
            fingerprint: fingerprint,
            id: 'lr',
          ),
        ],
      );
      await h.pump(tester);
      expect(find.text('Living room PC'), findsOneWidget);
      expect(find.text('Ready to pair'), findsOneWidget);
    });

    testWidgets('a failing network search says so and offers the manual way', (
      tester,
    ) async {
      final h = Harness(discoveryFails: true);
      await h.pump(tester);
      expect(find.byKey(const ValueKey('discovery-failed')), findsOneWidget);
      expect(find.text('Enter pairing code'), findsOneWidget);
    });

    testWidgets(
      'typed code: the fingerprint is confirmed before any proof is sent',
      (tester) async {
        final h = Harness();
        await h.pump(tester);
        await tester.tap(find.byKey(const ValueKey('enter-code')));
        await h.settle(tester);
        expect(find.text('Enter address manually'), findsWidgets);

        await tester.enterText(
          find.byKey(const ValueKey('manual-address')),
          'nonsense',
        );
        await tester.tap(find.byKey(const ValueKey('manual-continue')));
        await tester.pump();
        expect(
          find.text('Enter an address like 192.168.1.20:47290.'),
          findsOneWidget,
        );

        await tester.enterText(
          find.byKey(const ValueKey('manual-address')),
          '10.0.2.2:47290',
        );
        await tester.tap(find.byKey(const ValueKey('manual-continue')));
        await h.settle(tester);

        // The short fingerprint is shown; there is no code field yet.
        expect(find.text('Check the fingerprint'), findsOneWidget);
        expect(find.byKey(const ValueKey('short-fingerprint')), findsOneWidget);
        expect(find.text('AB12 CD34'), findsOneWidget);
        expect(find.byKey(const ValueKey('pairing-code')), findsNothing);
        expect(h.pairing.pairAttempts, 0);

        await tester.tap(find.byKey(const ValueKey('fingerprint-matches')));
        await h.settle(tester);
        expect(
          h.pairing.pairAttempts,
          0,
          reason: 'nothing sent until a code is typed',
        );
        await tester.enterText(
          find.byKey(const ValueKey('pairing-code')),
          '482913',
        );
        await tester.tap(find.byKey(const ValueKey('pair-submit')));
        await h.settle(tester, 12);

        expect(h.pairing.proofs, ['10.0.2.2:47290|$fingerprint|482913']);
        expect(h.session.desktops.single.id, 'typed-desk');
        expect(h.session.desktop!.token, 'typed-token');
        expect((await h.store.load()).single.id, 'typed-desk');
        expect(await h.store.activeId(), 'typed-desk');
        // Landed on Now playing and connecting to the new desktop.
        expect(find.text('Typed desktop'), findsOneWidget);
      },
    );

    testWidgets('a wrong code shows an error and allows another try', (
      tester,
    ) async {
      final h = Harness();
      h.pairing.failWith = const PairingException(PairingFailure.wrongCode);
      await h.pump(tester);
      await tester.tap(find.byKey(const ValueKey('enter-code')));
      await h.settle(tester);
      await tester.enterText(
        find.byKey(const ValueKey('manual-address')),
        '10.0.2.2:47290',
      );
      await tester.tap(find.byKey(const ValueKey('manual-continue')));
      await h.settle(tester);
      await tester.tap(find.byKey(const ValueKey('fingerprint-matches')));
      await h.settle(tester);
      await tester.enterText(
        find.byKey(const ValueKey('pairing-code')),
        '111111',
      );
      await tester.tap(find.byKey(const ValueKey('pair-submit')));
      await h.settle(tester);
      expect(
        find.text(
          'That code is wrong or has expired. Check the desktop for a new one.',
        ),
        findsOneWidget,
      );
      expect(h.session.desktops, isEmpty);
      h.pairing.failWith = null;
      await tester.tap(find.byKey(const ValueKey('pair-submit')));
      await h.settle(tester, 12);
      expect(h.session.desktops.single.id, 'typed-desk');
    });

    testWidgets('a mismatch with the advertised fingerprint blocks pairing', (
      tester,
    ) async {
      final h = Harness(
        discovered: [
          DiscoveredDesktop(
            name: 'Spoof',
            addresses: const [HostPort('192.168.1.99', 47290)],
            fingerprint: 'cd' * 32,
            id: 'x',
          ),
        ],
      );
      await h.pump(tester);
      await tester.tap(find.byKey(const ValueKey('pair-Spoof')));
      await h.settle(tester);
      expect(
        find.byKey(const ValueKey('fingerprint-mismatch')),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('fingerprint-matches')), findsNothing);
    });

    testWidgets('an unreachable address offers Try again', (tester) async {
      final h = Harness();
      h.pairing.probeFails = true;
      await h.pump(tester);
      await tester.tap(find.byKey(const ValueKey('enter-code')));
      await h.settle(tester);
      await tester.enterText(
        find.byKey(const ValueKey('manual-address')),
        '10.9.9.9:1',
      );
      await tester.tap(find.byKey(const ValueKey('manual-continue')));
      await h.settle(tester);
      expect(find.byKey(const ValueKey('probe-error')), findsOneWidget);
      h.pairing.probeFails = false;
      await tester.tap(find.text('Try again'));
      await h.settle(tester);
      expect(find.text('AB12 CD34'), findsOneWidget);
    });

    testWidgets('QR scan pairs without a confirmation step', (tester) async {
      late void Function(String) feed;
      final h = Harness(
        scanner: (context, onCode) {
          feed = onCode;
          return const ColoredBox(color: Colors.black);
        },
      );
      await h.pump(tester);
      await tester.tap(find.byKey(const ValueKey('scan-qr')));
      await h.settle(tester);

      feed('https://not-segue.example');
      await h.settle(tester);
      expect(find.text('That is not a Segue pairing code.'), findsOneWidget);
      expect(h.pairing.pairAttempts, 0);

      feed(
        'segue://pair?h=studio&a=10.0.2.2:47290&fp=$fingerprint&c=482913&n=Studio%20desktop',
      );
      await h.settle(tester, 12);
      expect(h.pairing.pairAttempts, 1);
      expect(
        h.pairing.proofs,
        isEmpty,
        reason: 'QR sends the code, not a proof',
      );
      expect(h.session.desktops.single.id, 'qr-desk');
      expect(h.session.desktop!.fingerprint, fingerprint);
    });

    testWidgets('paired desktops can be switched and forgotten', (
      tester,
    ) async {
      final h = Harness(
        stored: [
          record(),
          record(id: 'desk2', name: 'Living room'),
        ],
      );
      await h.pump(tester);
      await h.connect(tester);
      await tapTab(tester, 'Devices');
      await h.settle(tester);
      expect(find.text('Paired desktops'), findsOneWidget);
      expect(find.text('Living room'), findsOneWidget);

      await tester.ensureVisible(find.byKey(const ValueKey('switch-desk2')));
      await tester.tap(find.byKey(const ValueKey('switch-desk2')));
      await h.settle(tester);
      expect(h.session.desktop!.id, 'desk2');
      expect(await h.store.activeId(), 'desk2');

      await tester.ensureVisible(find.byKey(const ValueKey('forget-desk2')));
      await tester.tap(find.byKey(const ValueKey('forget-desk2')));
      await h.settle(tester);
      expect(find.text('Forget Living room?'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('forget-confirm')));
      await h.settle(tester);
      expect(h.session.desktops.map((d) => d.id), ['desk1']);
      expect(h.session.desktop!.id, 'desk1');
    });
  });

  testWidgets('the media session follows the connection', (tester) async {
    final h = Harness(stored: [record()]);
    await h.pump(tester);
    expect(h.media.events, isEmpty);
    await h.connect(tester);
    expect(h.media.events.first, 'start');
    expect(h.media.events, contains('publish'));
    await h.sockets.sockets.last.serverClose(closeCodeRevoked);
    await h.settle(tester);
    expect(h.media.events.last, 'stop');
  });
}
