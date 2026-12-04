//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'current_output.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class CurrentOutput {
  /// Returns a new [CurrentOutput] instance.
  CurrentOutput({this.device, this.name});

  /// Device id; `null` is the system default.
  @JsonKey(name: r'device', required: false, includeIfNull: false)
  final String? device;

  /// Display name, when known.
  @JsonKey(name: r'name', required: false, includeIfNull: false)
  final String? name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is CurrentOutput && other.device == device && other.name == name;

  @override
  int get hashCode =>
      (device == null ? 0 : device.hashCode) +
      (name == null ? 0 : name.hashCode);

  factory CurrentOutput.fromJson(Map<String, dynamic> json) =>
      _$CurrentOutputFromJson(json);

  Map<String, dynamic> toJson() => _$CurrentOutputToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
