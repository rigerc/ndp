import 'package:dio/dio.dart';
import 'package:segue_remote_api/segue_remote_api.dart' as gen;

import '../net/pinned_http.dart';
import '../store/desktop_record.dart';
import 'pairing_payload.dart';
import 'proof.dart';

/// Why pairing did not work.
enum PairingFailure {
  /// The code was wrong, expired or already used.
  wrongCode,

  /// Too many attempts; try again in a minute.
  rateLimited,

  /// The desktop could not be reached, or its certificate did not match.
  unreachable,

  /// Anything else (the desktop refused the request).
  failed,
}

class PairingException implements Exception {
  const PairingException(this.failure, [this.detail]);
  final PairingFailure failure;
  final String? detail;

  @override
  String toString() => 'PairingException($failure, $detail)';
}

/// Talks to a desktop to pair with it.
abstract class PairingService {
  /// Connects to [address] and returns the SHA-256 fingerprint of the
  /// certificate it presents. Used to show the short fingerprint for the
  /// person to confirm before a proof is sent.
  Future<String> probe(HostPort address);

  /// QR path: pins the fingerprint from the code and sends the code.
  Future<DesktopRecord> pairWithQr(PairingPayload payload);

  /// Typed-code path: sends an HMAC proof over a connection pinned to
  /// [fingerprintSeen] (the fingerprint the person confirmed), never the code
  /// itself.
  Future<DesktopRecord> pairWithTypedCode({
    required HostPort address,
    required String fingerprintSeen,
    required String code,
  });
}

class DioPairingService implements PairingService {
  DioPairingService({
    this.deviceName = 'Android phone',
    Dio Function(HostPort address, String fingerprint)? dioFactory,
    Future<String> Function(HostPort address)? prober,
  }) : _dioFactory =
           dioFactory ??
           ((address, fp) => pinnedDio(address: address, fingerprintHex: fp)),
       _prober = prober ?? probeFingerprint;

  final String deviceName;
  final Dio Function(HostPort address, String fingerprint) _dioFactory;
  final Future<String> Function(HostPort address) _prober;

  @override
  Future<String> probe(HostPort address) async {
    try {
      return await _prober(address);
    } on Object catch (e) {
      throw PairingException(PairingFailure.unreachable, '$e');
    }
  }

  @override
  Future<DesktopRecord> pairWithQr(PairingPayload payload) async {
    PairingException? last;
    for (final address in payload.addresses) {
      try {
        final response = await _pair(
          address,
          payload.fingerprint,
          gen.PairRequest(deviceName: deviceName, code: payload.code),
        );
        return _record(response, payload.fingerprint, [
          address,
          ...payload.addresses.where((a) => a != address),
        ]);
      } on PairingException catch (e) {
        if (e.failure != PairingFailure.unreachable) rethrow;
        last = e;
      }
    }
    throw last ?? const PairingException(PairingFailure.unreachable);
  }

  @override
  Future<DesktopRecord> pairWithTypedCode({
    required HostPort address,
    required String fingerprintSeen,
    required String code,
  }) async {
    final nonce = newNonce();
    final proof = pairingProof(
      code: code,
      fingerprintHex: fingerprintSeen,
      nonce: nonce,
    );
    final response = await _pair(
      address,
      fingerprintSeen,
      gen.PairRequest(deviceName: deviceName, nonce: nonce, proof: proof),
    );
    return _record(response, fingerprintSeen, [address]);
  }

  Future<gen.PairResponse> _pair(
    HostPort address,
    String fingerprint,
    gen.PairRequest request,
  ) async {
    final dio = _dioFactory(address, fingerprint);
    try {
      final r = await gen.SegueRemoteApi(
        dio: dio,
        interceptors: const [],
      ).getPairingApi().pair(pairRequest: request);
      final data = r.data;
      if (data == null) throw const PairingException(PairingFailure.failed);
      return data;
    } on DioException catch (e) {
      final status = e.response?.statusCode;
      if (status == 401) throw const PairingException(PairingFailure.wrongCode);
      if (status == 429) {
        throw const PairingException(PairingFailure.rateLimited);
      }
      if (status != null) {
        throw PairingException(PairingFailure.failed, '$status');
      }
      throw PairingException(PairingFailure.unreachable, '${e.error ?? e}');
    }
  }

  DesktopRecord _record(
    gen.PairResponse response,
    String fingerprint,
    List<HostPort> addresses,
  ) => DesktopRecord(
    id: response.desktop.id,
    name: response.desktop.name,
    token: response.token,
    fingerprint: fingerprint,
    addresses: addresses,
  );
}
