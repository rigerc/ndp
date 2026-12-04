//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch_one_of4.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatchOneOf4 {
  /// Returns a new [QueuePatchOneOf4] instance.
  QueuePatchOneOf4({this.index, required this.op});

  /// The new current index.
  // minimum: 0
  @JsonKey(name: r'index', required: false, includeIfNull: false)
  final int? index;

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOneOf4OpEnum op;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueuePatchOneOf4 && other.index == index && other.op == op;

  @override
  int get hashCode => (index == null ? 0 : index.hashCode) + op.hashCode;

  factory QueuePatchOneOf4.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchOneOf4FromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchOneOf4ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOneOf4OpEnum {
  @JsonValue(r'current')
  current(r'current');

  const QueuePatchOneOf4OpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
