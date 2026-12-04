//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/restorable_queue.dart';
import 'package:segue_remote_api/src/model/queue_source_info.dart';
import 'package:segue_remote_api/src/model/queue_item.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_state.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueState {
  /// Returns a new [QueueState] instance.
  QueueState({
    this.current,

    required this.items,

    this.restorableQueue,

    this.source_,

    required this.version,
  });

  /// Index of the current entry.
  // minimum: 0
  @JsonKey(name: r'current', required: false, includeIfNull: false)
  final int? current;

  /// The entries in natural (unshuffled) order.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<QueueItem> items;

  /// A restorable server queue, when one is offered.
  @JsonKey(name: r'restorableQueue', required: false, includeIfNull: false)
  final RestorableQueue? restorableQueue;

  /// Where the queue came from.
  @JsonKey(name: r'source', required: false, includeIfNull: false)
  final QueueSourceInfo? source_;

  /// Version of this state.
  // minimum: 0
  @JsonKey(name: r'version', required: true, includeIfNull: false)
  final int version;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueState &&
          other.current == current &&
          other.items == items &&
          other.restorableQueue == restorableQueue &&
          other.source_ == source_ &&
          other.version == version;

  @override
  int get hashCode =>
      (current == null ? 0 : current.hashCode) +
      items.hashCode +
      (restorableQueue == null ? 0 : restorableQueue.hashCode) +
      (source_ == null ? 0 : source_.hashCode) +
      version.hashCode;

  factory QueueState.fromJson(Map<String, dynamic> json) =>
      _$QueueStateFromJson(json);

  Map<String, dynamic> toJson() => _$QueueStateToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
