//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/desktop_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'pair_response.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PairResponse {
  /// Returns a new [PairResponse] instance.
  PairResponse({
    required this.desktop,

    required this.deviceId,

    required this.scopes,

    required this.token,
  });

  /// The desktop that issued the token.
  @JsonKey(name: r'desktop', required: true, includeIfNull: false)
  final DesktopInfo desktop;

  /// The id of this device in the desktop's list.
  @JsonKey(name: r'deviceId', required: true, includeIfNull: false)
  final String deviceId;

  /// The granted scopes. Open.
  @JsonKey(name: r'scopes', required: true, includeIfNull: false)
  final List<String> scopes;

  /// The device token: 32 random bytes, base64url without padding. Send it as `Authorization: Bearer <token>`. Shown once; the desktop keeps only its SHA-256.
  @JsonKey(name: r'token', required: true, includeIfNull: false)
  final String token;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PairResponse &&
          other.desktop == desktop &&
          other.deviceId == deviceId &&
          other.scopes == scopes &&
          other.token == token;

  @override
  int get hashCode =>
      desktop.hashCode + deviceId.hashCode + scopes.hashCode + token.hashCode;

  factory PairResponse.fromJson(Map<String, dynamic> json) =>
      _$PairResponseFromJson(json);

  Map<String, dynamic> toJson() => _$PairResponseToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
