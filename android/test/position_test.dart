import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/core/wave.dart';
import 'package:ndp_remote/data/remote/events.dart';
import 'package:ndp_remote/data/remote/position.dart';
import 'package:ndp_remote/data/remote/rules.dart';

void main() {
  const playing = PositionAnchor(positionMs: 10000, atUnixMs: 1000, rate: 1.0);
  const paused = PositionAnchor(positionMs: 10000, atUnixMs: 1000, rate: 0.0);

  group('interpolatePosition', () {
    test('moves with the anchor while playing', () {
      expect(interpolatePosition(playing, localNowMs: 1000), 10000);
      expect(interpolatePosition(playing, localNowMs: 3500), 12500);
    });

    test('does not move while paused', () {
      expect(interpolatePosition(paused, localNowMs: 99999), 10000);
    });

    test('honours the playback rate', () {
      const fast = PositionAnchor(positionMs: 0, atUnixMs: 0, rate: 1.5);
      expect(interpolatePosition(fast, localNowMs: 2000), 3000);
    });

    test('stops at the duration and never goes negative', () {
      expect(
        interpolatePosition(playing, localNowMs: 900000, durationMs: 60000),
        60000,
      );
      expect(interpolatePosition(playing, localNowMs: 0), 10000);
      const early = PositionAnchor(positionMs: 0, atUnixMs: 5000, rate: 1);
      expect(interpolatePosition(early, localNowMs: 1000), 0);
    });

    test('shifts by the clock offset', () {
      // The phone's clock is 5 s ahead of the desktop's.
      expect(
        interpolatePosition(playing, localNowMs: 6000, clockOffsetMs: 5000),
        10000,
      );
      expect(
        interpolatePosition(playing, localNowMs: 8000, clockOffsetMs: 5000),
        12000,
      );
    });
  });

  group('ClockSync', () {
    test('the Date header gives a first estimate', () {
      final sync = ClockSync();
      // Desktop says 12:00:00 (+0.5 s middle); the phone read it at 12:00:07.5.
      final date = DateTime.fromMillisecondsSinceEpoch(100000);
      sync.observeDate(date, 107500);
      expect(sync.offsetMs, 7000);
    });

    test('anchors can only lower the estimate', () {
      final sync = ClockSync();
      sync.observeDate(DateTime.fromMillisecondsSinceEpoch(100000), 107500);
      sync.observeAnchor(
        const PositionAnchor(positionMs: 0, atUnixMs: 100000, rate: 1),
        109000,
      );
      expect(sync.offsetMs, 7000, reason: 'a higher candidate is ignored');
      sync.observeAnchor(
        const PositionAnchor(positionMs: 0, atUnixMs: 100000, rate: 1),
        106200,
      );
      expect(sync.offsetMs, 6200);
    });

    test('works from anchors alone', () {
      final sync = ClockSync()
        ..observeAnchor(
          const PositionAnchor(positionMs: 0, atUnixMs: 1000, rate: 1),
          1040,
        );
      expect(sync.offsetMs, 40);
    });
  });

  group('wave bars', () {
    test('FNV-1a matches the desktop vectors', () {
      expect(hashSeed(''), 0xcbf29ce484222325);
      expect(hashSeed('a'), 0xaf63dc4c8601ec8c);
    });

    test('bars are deterministic, in range and seed dependent', () {
      final a = waveBars('Harbour Lights', 56);
      expect(a.length, 56);
      expect(a.every((h) => h >= 0.14 && h <= 0.95), isTrue);
      expect(waveBars('Harbour Lights', 56), a);
      expect(waveBars('Other song', 56), isNot(a));
      expect(waveBars('x', 0), isEmpty);
    });
  });

  group('smart playlist rules', () {
    test('flattens nested groups with depth', () {
      final rows = ruleRows({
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
      });
      expect(rows[0], isA<RuleGroup>().having((g) => g.matchAll, 'all', true));
      final c = rows[1] as RuleCondition;
      expect(
        (c.depth, c.field, c.operator, c.value),
        (1, 'Title', 'contains', 'love'),
      );
      expect(rows[2], isA<RuleGroup>().having((g) => g.matchAll, 'all', false));
      expect(rows[2].depth, 1);
      final nested = rows[3] as RuleCondition;
      expect(
        (nested.depth, nested.field, nested.operator),
        (2, 'Rating', 'gt'),
      );
      expect((rows[4] as RuleCondition).value, '30');
      expect((rows[5] as RuleOption).name, 'sort');
      expect((rows[6] as RuleOption).value, '100');
    });

    test('unknown shapes do not throw', () {
      expect(ruleRows(null), isEmpty);
      expect(ruleRows('text'), isEmpty);
      expect(ruleRows({'weird': 1}).length, 1);
    });
  });
}
