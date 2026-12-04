//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_item.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch_one_of.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatchOneOf {
  /// Returns a new [QueuePatchOneOf] instance.
  QueuePatchOneOf({this.current, required this.items, required this.op});

  /// The new current index.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// The new entries.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<QueueItem> items;

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOneOfOpEnum op;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueuePatchOneOf &&
          other.current == current &&
          other.items == items &&
          other.op == op;

  @override
  int get hashCode =>
      (current == null ? 0 : current.hashCode) + items.hashCode + op.hashCode;

  factory QueuePatchOneOf.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchOneOfFromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchOneOfToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOneOfOpEnum {
  @JsonValue(r'reset')
  reset(r'reset');

  const QueuePatchOneOfOpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
