import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/data/net/pinned_http.dart';
import 'package:ndp_remote/data/pairing/pairing_payload.dart';

void main() {
  late HttpServer server;
  late String realFingerprint;

  setUp(() async {
    realFingerprint = File(
      'test/support/test_cert.sha256',
    ).readAsStringSync().trim();
    final context = SecurityContext()
      ..useCertificateChain('test/support/test_cert.pem')
      ..usePrivateKey('test/support/test_key.pem');
    server = await HttpServer.bindSecure(
      InternetAddress.loopbackIPv4,
      0,
      context,
    );
    server.listen((request) {
      request.response
        ..write('hello')
        ..close();
    });
  });

  tearDown(() => server.close(force: true));

  Future<String> get(HttpClient client) async {
    final request = await client.getUrl(
      Uri.parse('https://127.0.0.1:${server.port}/'),
    );
    final response = await request.close();
    return response.transform(const SystemEncoding().decoder).join();
  }

  test('accepts the certificate with the pinned SHA-256', () async {
    final client = pinnedHttpClient(realFingerprint);
    addTearDown(client.close);
    expect(await get(client), 'hello');
  });

  test('the pin is case-insensitive', () async {
    final client = pinnedHttpClient(realFingerprint.toUpperCase());
    addTearDown(client.close);
    expect(await get(client), 'hello');
  });

  test('rejects any other certificate', () async {
    final client = pinnedHttpClient('00' * 32);
    addTearDown(client.close);
    await expectLater(get(client), throwsA(isA<HandshakeException>()));
  });

  test('rejects when no fingerprint matches, even an empty one', () async {
    final client = pinnedHttpClient('');
    addTearDown(client.close);
    await expectLater(get(client), throwsA(isA<HandshakeException>()));
  });

  test('probeFingerprint reads the presented fingerprint', () async {
    expect(
      await probeFingerprint(HostPort('127.0.0.1', server.port)),
      realFingerprint,
    );
  });
}
