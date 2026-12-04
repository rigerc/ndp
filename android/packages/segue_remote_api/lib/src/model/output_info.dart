//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'output_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class OutputInfo {
  /// Returns a new [OutputInfo] instance.
  OutputInfo({required this.id, required this.isDefault, required this.name});

  /// Id for `PUT /outputs/current`.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// Whether it is the system default.
  @JsonKey(name: r'isDefault', required: true, includeIfNull: false)
  final bool isDefault;

  /// Display name.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is OutputInfo &&
          other.id == id &&
          other.isDefault == isDefault &&
          other.name == name;

  @override
  int get hashCode => id.hashCode + isDefault.hashCode + name.hashCode;

  factory OutputInfo.fromJson(Map<String, dynamic> json) =>
      _$OutputInfoFromJson(json);

  Map<String, dynamic> toJson() => _$OutputInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
