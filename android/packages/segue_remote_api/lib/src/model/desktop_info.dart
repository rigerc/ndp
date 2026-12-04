//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'desktop_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class DesktopInfo {
  /// Returns a new [DesktopInfo] instance.
  DesktopInfo({required this.id, required this.name});

  /// A stable random id of this desktop installation (also the `id` TXT record of the mDNS advertisement).
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// The name shown to the user and advertised over mDNS.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is DesktopInfo && other.id == id && other.name == name;

  @override
  int get hashCode => id.hashCode + name.hashCode;

  factory DesktopInfo.fromJson(Map<String, dynamic> json) =>
      _$DesktopInfoFromJson(json);

  Map<String, dynamic> toJson() => _$DesktopInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
