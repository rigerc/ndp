//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_patch_one_of2.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of5.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of3.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of4.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of1.dart';
import 'package:segue_remote_api/src/model/queue_item.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatch {
  /// Returns a new [QueuePatch] instance.
  QueuePatch({
    this.current,

    required this.items,

    required this.op,

    required this.index,

    required this.from,

    required this.to,
  });

  /// Current index after the change.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// The new entries.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<QueueItem> items;

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOpEnum op;

  /// The new current index.
  // minimum: 0
  @JsonKey(name: r'index', required: true, includeIfNull: false)
  final int index;

  /// Where it was.
  // minimum: 0
  @JsonKey(name: r'from', required: true, includeIfNull: false)
  final int from;

  /// Where it is now.
  // minimum: 0
  @JsonKey(name: r'to', required: true, includeIfNull: false)
  final int to;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueuePatch &&
          other.current == current &&
          other.items == items &&
          other.op == op &&
          other.index == index &&
          other.from == from &&
          other.to == to;

  @override
  int get hashCode =>
      current.hashCode +
      items.hashCode +
      op.hashCode +
      index.hashCode +
      from.hashCode +
      to.hashCode;

  factory QueuePatch.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchFromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOpEnum {
  @JsonValue(r'meta')
  meta(r'meta');

  const QueuePatchOpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
