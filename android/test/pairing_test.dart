import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/core/format.dart';
import 'package:ndp_remote/data/pairing/pairing_payload.dart';
import 'package:ndp_remote/data/pairing/proof.dart';

void main() {
  const fp = 'ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12cd34ef56ab12';

  group('PairingPayload.parse', () {
    test('reads every field and percent-decodes them', () {
      final p = PairingPayload.parse(
        'segue://pair?h=BSGB-H1-ARCH&a=192.168.178.88:47290,100.69.113.59:47290'
        '&fp=$fp&c=966328&n=Headless%20Segue',
      );
      expect(p.host, 'BSGB-H1-ARCH');
      expect(p.name, 'Headless Segue');
      expect(p.code, '966328');
      expect(p.fingerprint, fp);
      expect(p.addresses, const [
        HostPort('192.168.178.88', 47290),
        HostPort('100.69.113.59', 47290),
      ]);
    });

    test('handles IPv6 addresses in brackets (encoded or not)', () {
      final p = PairingPayload.parse(
        'segue://pair?h=h&a=%5Bfd00%3A%3A1%5D%3A47290,[2001:db8::2]:5&fp=$fp&c=123456&n=x',
      );
      expect(p.addresses, const [
        HostPort('fd00::1', 47290),
        HostPort('2001:db8::2', 5),
      ]);
      expect(p.addresses.first.baseUrl, 'https://[fd00::1]:47290');
      expect(p.addresses.first.toString(), '[fd00::1]:47290');
    });

    test(
      'upper-case fingerprints are lower-cased; name falls back to host',
      () {
        final p = PairingPayload.parse(
          'segue://pair?h=studio&a=1.2.3.4:5&fp=${fp.toUpperCase()}&c=123456',
        );
        expect(p.fingerprint, fp);
        expect(p.name, 'studio');
      },
    );

    test('rejects anything that is not a pairing code', () {
      for (final text in [
        'https://example.com',
        'segue://other?x=1',
        'segue://pair?h=h&a=1.2.3.4:5&c=123456',
        'segue://pair?h=h&a=1.2.3.4:5&fp=abc&c=123456',
        'segue://pair?h=h&a=1.2.3.4:5&fp=$fp',
        'segue://pair?h=h&a=nonsense&fp=$fp&c=1',
        '',
      ]) {
        expect(
          () => PairingPayload.parse(text),
          throwsA(isA<FormatException>()),
          reason: text,
        );
      }
    });
  });

  test('HostPort.tryParse', () {
    expect(
      HostPort.tryParse('10.0.2.2:47290'),
      const HostPort('10.0.2.2', 47290),
    );
    expect(
      HostPort.tryParse(' studio.local:1 '),
      const HostPort('studio.local', 1),
    );
    expect(HostPort.tryParse('[::1]:80'), const HostPort('::1', 80));
    expect(HostPort.tryParse('10.0.2.2'), isNull);
    expect(HostPort.tryParse('10.0.2.2:0'), isNull);
    expect(HostPort.tryParse('10.0.2.2:99999'), isNull);
    expect(HostPort.tryParse('::1:80'), isNull);
    expect(HostPort.tryParse(''), isNull);
  });

  test('pairing proof matches the known answer', () {
    expect(
      pairingProof(
        code: '482913',
        fingerprintHex: 'ab' * 32,
        nonce: 'nonce-12345678',
      ),
      'd1749ae64610039a1f2439317a0300e7e4cca16a6c14e74611958b575c7ee8f7',
    );
  });

  test('the proof depends on the fingerprint the phone saw', () {
    String proof(String f) =>
        pairingProof(code: '482913', fingerprintHex: f, nonce: 'n' * 16);
    expect(proof('ab' * 32), isNot(proof('cd' * 32)));
  });

  test('nonces are 32 hex characters and differ', () {
    final a = newNonce();
    final b = newNonce();
    expect(a, matches(RegExp(r'^[0-9a-f]{32}$')));
    expect(a, isNot(b));
  });

  test('short fingerprint is the first 8 digits, upper case, grouped', () {
    expect(shortFingerprint(fp), 'AB12 CD34');
    expect(shortFingerprint('0123456789abcdef'), '0123 4567');
    expect(shortFingerprint('ab'), 'AB');
  });

  test('formatMs', () {
    expect(formatMs(0), '0:00');
    expect(formatMs(65000), '1:05');
    expect(formatMs(3661000), '1:01:01');
    expect(formatMs(-5), '0:00');
  });
}
