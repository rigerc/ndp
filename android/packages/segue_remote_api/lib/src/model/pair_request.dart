//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'pair_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PairRequest {
  /// Returns a new [PairRequest] instance.
  PairRequest({this.code, required this.deviceName, this.nonce, this.proof});

  /// The six-digit code, digits only. QR path.
  @JsonKey(name: r'code', required: false, includeIfNull: false)
  final String? code;

  /// A name for this phone, shown in the desktop's device list (1 to 64 characters).
  @JsonKey(name: r'deviceName', required: true, includeIfNull: false)
  final String deviceName;

  /// A random string (8 to 128 characters) chosen by the phone. Required with `proof`.
  @JsonKey(name: r'nonce', required: false, includeIfNull: false)
  final String? nonce;

  /// Lower-case hex of `HMAC-SHA256(key = code, msg = fingerprint || nonce)`, where `fingerprint` is the lower-case hex SHA-256 of the certificate the phone actually saw (from mDNS or its own TLS session) and `code` and `nonce` are used as their UTF-8 text. Typed-code path.
  @JsonKey(name: r'proof', required: false, includeIfNull: false)
  final String? proof;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PairRequest &&
          other.code == code &&
          other.deviceName == deviceName &&
          other.nonce == nonce &&
          other.proof == proof;

  @override
  int get hashCode =>
      (code == null ? 0 : code.hashCode) +
      deviceName.hashCode +
      (nonce == null ? 0 : nonce.hashCode) +
      (proof == null ? 0 : proof.hashCode);

  factory PairRequest.fromJson(Map<String, dynamic> json) =>
      _$PairRequestFromJson(json);

  Map<String, dynamic> toJson() => _$PairRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
