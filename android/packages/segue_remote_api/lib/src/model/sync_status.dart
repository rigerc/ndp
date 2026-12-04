//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/sync_status_one_of.dart';
import 'package:segue_remote_api/src/model/sync_status_one_of1.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'sync_status.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SyncStatus {
  /// Returns a new [SyncStatus] instance.
  SyncStatus({
    required this.status,

    required this.done,

    required this.mode,

    required this.phase,

    this.total,
  });

  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final SyncStatusStatusEnum status;

  /// Items done in this phase.
  // minimum: 0
  @JsonKey(name: r'done', required: true, includeIfNull: false)
  final int done;

  /// `full` or `incremental`.
  @JsonKey(name: r'mode', required: true, includeIfNull: false)
  final String mode;

  /// Phase name: `libraries`, `albums`, `songs`, `prune`, `playlists`.
  @JsonKey(name: r'phase', required: true, includeIfNull: false)
  final String phase;

  /// Items expected, when known.
  // minimum: 0
  @JsonKey(name: r'total', required: false, includeIfNull: false)
  final int? total;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SyncStatus &&
          other.status == status &&
          other.done == done &&
          other.mode == mode &&
          other.phase == phase &&
          other.total == total;

  @override
  int get hashCode =>
      status.hashCode +
      done.hashCode +
      mode.hashCode +
      phase.hashCode +
      total.hashCode;

  factory SyncStatus.fromJson(Map<String, dynamic> json) =>
      _$SyncStatusFromJson(json);

  Map<String, dynamic> toJson() => _$SyncStatusToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum SyncStatusStatusEnum {
  @JsonValue(r'syncing')
  syncing(r'syncing');

  const SyncStatusStatusEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
