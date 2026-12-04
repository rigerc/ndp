//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_patch_one_of3.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueuePatchOneOf3 {
  /// Returns a new [QueuePatchOneOf3] instance.
  QueuePatchOneOf3({
    this.current,

    required this.from,

    required this.op,

    required this.to,
  });

  /// Current index after the change.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// Where it was.
  // minimum: 0
  @JsonKey(name: r'from', required: true, includeIfNull: false)
  final int from;

  @JsonKey(name: r'op', required: true, includeIfNull: false)
  final QueuePatchOneOf3OpEnum op;

  /// Where it is now.
  // minimum: 0
  @JsonKey(name: r'to', required: true, includeIfNull: false)
  final int to;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueuePatchOneOf3 &&
          other.current == current &&
          other.from == from &&
          other.op == op &&
          other.to == to;

  @override
  int get hashCode =>
      (current == null ? 0 : current.hashCode) +
      from.hashCode +
      op.hashCode +
      to.hashCode;

  factory QueuePatchOneOf3.fromJson(Map<String, dynamic> json) =>
      _$QueuePatchOneOf3FromJson(json);

  Map<String, dynamic> toJson() => _$QueuePatchOneOf3ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueuePatchOneOf3OpEnum {
  @JsonValue(r'move')
  move(r'move');

  const QueuePatchOneOf3OpEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
