import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:crypto/crypto.dart';
import 'package:dio/dio.dart';
import 'package:dio/io.dart';

import '../pairing/pairing_payload.dart';

/// Lower-case hex SHA-256 of a DER certificate.
String certificateFingerprint(Uint8List der) => sha256.convert(der).toString();

/// An [HttpClient] that trusts exactly one certificate: the one whose
/// SHA-256 (of the DER bytes) equals [fingerprintHex]. System roots are not
/// loaded, so every certificate goes through the callback and anything else
/// is rejected, whatever its name or issuer.
HttpClient pinnedHttpClient(
  String fingerprintHex, {
  Duration connectTimeout = const Duration(seconds: 5),
}) {
  final expected = fingerprintHex.toLowerCase();
  final client = HttpClient(context: SecurityContext(withTrustedRoots: false));
  client.connectionTimeout = connectTimeout;
  client.badCertificateCallback = (cert, host, port) =>
      certificateFingerprint(cert.der) == expected;
  return client;
}

/// A [Dio] for one desktop address, pinned to [fingerprintHex].
Dio pinnedDio({
  required HostPort address,
  required String fingerprintHex,
  String? token,
}) {
  final dio = Dio(
    BaseOptions(
      baseUrl: address.baseUrl,
      connectTimeout: const Duration(seconds: 5),
      receiveTimeout: const Duration(seconds: 15),
      sendTimeout: const Duration(seconds: 10),
    ),
  );
  dio.httpClientAdapter = IOHttpClientAdapter(
    createHttpClient: () => pinnedHttpClient(fingerprintHex),
  );
  if (token != null) {
    dio.options.headers['Authorization'] = 'Bearer $token';
  }
  return dio;
}

/// Connects to [address], reads the fingerprint of the certificate it
/// presents and closes. Only for showing the fingerprint to a person before
/// they confirm it; nothing is sent over this connection.
Future<String> probeFingerprint(
  HostPort address, {
  Duration timeout = const Duration(seconds: 5),
}) async {
  Uint8List? der;
  final socket = await SecureSocket.connect(
    address.host,
    address.port,
    context: SecurityContext(withTrustedRoots: false),
    onBadCertificate: (cert) {
      der = cert.der;
      return true;
    },
    timeout: timeout,
  );
  try {
    der ??= socket.peerCertificate?.der;
  } finally {
    socket.destroy();
  }
  if (der == null) throw const HandshakeException('No certificate');
  return certificateFingerprint(der!);
}
