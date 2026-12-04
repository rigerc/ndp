//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch_one_of2.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatchOneOf2 {
  /// Returns a new [QueuePatchOneOf2] instance.
  QueuePatchOneOf2({this.current, required this.index, required this.op});

  /// Current index after the change.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// The removed index.
  // minimum: 0
  @JsonKey(name: r'index', required: true, includeIfNull: false)
  final int index;

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOneOf2OpEnum op;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueuePatchOneOf2 &&
          other.current == current &&
          other.index == index &&
          other.op == op;

  @override
  int get hashCode =>
      (current == null ? 0 : current.hashCode) + index.hashCode + op.hashCode;

  factory QueuePatchOneOf2.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchOneOf2FromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchOneOf2ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOneOf2OpEnum {
  @JsonValue(r'remove')
  remove(r'remove');

  const QueuePatchOneOf2OpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
