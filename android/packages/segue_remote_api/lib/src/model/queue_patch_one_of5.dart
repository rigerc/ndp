//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch_one_of5.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatchOneOf5 {
  /// Returns a new [QueuePatchOneOf5] instance.
  QueuePatchOneOf5({required this.op});

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOneOf5OpEnum op;

  @override
  bool operator ==(Object other) =>
      identical(this, other) || other is QueuePatchOneOf5 && other.op == op;

  @override
  int get hashCode => op.hashCode;

  factory QueuePatchOneOf5.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchOneOf5FromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchOneOf5ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOneOf5OpEnum {
  @JsonValue(r'meta')
  meta(r'meta');

  const QueuePatchOneOf5OpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
