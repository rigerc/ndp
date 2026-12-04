//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'sync_status_one_of1.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SyncStatusOneOf1 {
  /// Returns a new [SyncStatusOneOf1] instance.
  SyncStatusOneOf1({
    required this.done,

    required this.mode,

    required this.phase,

    required this.status,

    this.total,
  });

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

  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final SyncStatusOneOf1StatusEnum status;

  /// Items expected, when known.
  // minimum: 0
  @JsonKey(name: r'total', required: false, includeIfNull: false)
  final int? total;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SyncStatusOneOf1 &&
          other.done == done &&
          other.mode == mode &&
          other.phase == phase &&
          other.status == status &&
          other.total == total;

  @override
  int get hashCode =>
      done.hashCode +
      mode.hashCode +
      phase.hashCode +
      status.hashCode +
      (total == null ? 0 : total.hashCode);

  factory SyncStatusOneOf1.fromJson(Map<String, dynamic> json) =>
      _$SyncStatusOneOf1FromJson(json);

  Map<String, dynamic> toJson() => _$SyncStatusOneOf1ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum SyncStatusOneOf1StatusEnum {
  @JsonValue(r'syncing')
  syncing(r'syncing');

  const SyncStatusOneOf1StatusEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
