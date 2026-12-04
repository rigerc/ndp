//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_item.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch_one_of1.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatchOneOf1 {
  /// Returns a new [QueuePatchOneOf1] instance.
  QueuePatchOneOf1({
    this.current,

    required this.index,

    required this.items,

    required this.op,
  });

  /// Current index after the change.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// Index of the first new entry.
  // minimum: 0
  @JsonKey(name: r'index', required: true, includeIfNull: false)
  final int index;

  /// The new entries.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<QueueItem> items;

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOneOf1OpEnum op;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueuePatchOneOf1 &&
          other.current == current &&
          other.index == index &&
          other.items == items &&
          other.op == op;

  @override
  int get hashCode =>
      (current == null ? 0 : current.hashCode) +
      index.hashCode +
      items.hashCode +
      op.hashCode;

  factory QueuePatchOneOf1.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchOneOf1FromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchOneOf1ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOneOf1OpEnum {
  @JsonValue(r'insert')
  insert(r'insert');

  const QueuePatchOneOf1OpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
