//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/features.dart';
import 'package:segue_remote_api/src/model/desktop_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'capabilities.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class Capabilities {
  /// Returns a new [Capabilities] instance.
  Capabilities({
    required this.apiVersion,

    required this.appVersion,

    required this.desktop,

    required this.features,

    required this.scopes,
  });

  /// The API version, `1` for everything under `/remote/v1`.
  // minimum: 0
  @JsonKey(name: r'apiVersion', required: true, includeIfNull: false)
  final int apiVersion;

  /// The Segue version of the desktop app.
  @JsonKey(name: r'appVersion', required: true, includeIfNull: false)
  final String appVersion;

  /// The desktop.
  @JsonKey(name: r'desktop', required: true, includeIfNull: false)
  final DesktopInfo desktop;

  /// Optional features.
  @JsonKey(name: r'features', required: true, includeIfNull: false)
  final Features features;

  /// Scope names this server knows. Open.
  @JsonKey(name: r'scopes', required: true, includeIfNull: false)
  final List<String> scopes;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Capabilities &&
          other.apiVersion == apiVersion &&
          other.appVersion == appVersion &&
          other.desktop == desktop &&
          other.features == features &&
          other.scopes == scopes;

  @override
  int get hashCode =>
      apiVersion.hashCode +
      appVersion.hashCode +
      desktop.hashCode +
      features.hashCode +
      scopes.hashCode;

  factory Capabilities.fromJson(Map<String, dynamic> json) =>
      _$CapabilitiesFromJson(json);

  Map<String, dynamic> toJson() => _$CapabilitiesToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
