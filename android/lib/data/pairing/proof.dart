import 'dart:convert';
import 'dart:math';

import 'package:crypto/crypto.dart';

/// The typed-code proof:
/// `hex(HMAC-SHA256(key = code, msg = fingerprintHex || nonce))`, lower case.
///
/// [fingerprintHex] is the fingerprint the phone saw, not the one the desktop
/// advertised, so a device that relays the request cannot reuse the proof.
String pairingProof({
  required String code,
  required String fingerprintHex,
  required String nonce,
}) {
  final mac = Hmac(sha256, utf8.encode(code));
  return mac.convert(utf8.encode(fingerprintHex + nonce)).toString();
}

/// A random 32-character nonce (the server wants 8 to 128).
String newNonce([Random? random]) {
  final r = random ?? Random.secure();
  const hex = '0123456789abcdef';
  return List.generate(32, (_) => hex[r.nextInt(16)]).join();
}
