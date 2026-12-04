//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_item.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'restorable_queue.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class RestorableQueue {
  /// Returns a new [RestorableQueue] instance.
  RestorableQueue({
    this.changedBy,

    this.current,

    required this.items,

    required this.positionMs,
  });

  /// Which client saved it.
  @JsonKey(name: r'changedBy', required: false, includeIfNull: false)
  final String? changedBy;

  /// Index of the current entry.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// The saved entries.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<QueueItem> items;

  /// Position in the current track, milliseconds.
  // minimum: 0
  @JsonKey(name: r'positionMs', required: true, includeIfNull: false)
  final int positionMs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is RestorableQueue &&
          other.changedBy == changedBy &&
          other.current == current &&
          other.items == items &&
          other.positionMs == positionMs;

  @override
  int get hashCode =>
      (changedBy == null ? 0 : changedBy.hashCode) +
      (current == null ? 0 : current.hashCode) +
      items.hashCode +
      positionMs.hashCode;

  factory RestorableQueue.fromJson(Map<String, dynamic> json) =>
      _$RestorableQueueFromJson(json);

  Map<String, dynamic> toJson() => _$RestorableQueueToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
