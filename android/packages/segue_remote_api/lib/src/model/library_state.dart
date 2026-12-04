//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/library_info.dart';
import 'package:segue_remote_api/src/model/sync_status.dart';
import 'package:segue_remote_api/src/model/counts_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_state.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryState {
  /// Returns a new [LibraryState] instance.
  LibraryState({
    required this.counts,

    this.error,

    this.filter,

    this.lastSynced,

    required this.libraries,

    required this.outboxPending,

    required this.sync_,
  });

  /// Row counts.
  @JsonKey(name: r'counts', required: true, includeIfNull: false)
  final CountsInfo counts;

  /// The last sync error, when it failed.
  @JsonKey(name: r'error', required: false, includeIfNull: false)
  final String? error;

  /// Library ids the desktop currently shows; `null` is all.
  @JsonKey(name: r'filter', required: false, includeIfNull: false)
  final List<int>? filter;

  /// When the last sync finished (ISO-8601).
  @JsonKey(name: r'lastSynced', required: false, includeIfNull: false)
  final String? lastSynced;

  /// Libraries on the server.
  @JsonKey(name: r'libraries', required: true, includeIfNull: false)
  final List<LibraryInfo> libraries;

  /// Loves, ratings and scrobbles waiting to reach the server.
  // minimum: 0
  @JsonKey(name: r'outboxPending', required: true, includeIfNull: false)
  final int outboxPending;

  /// Sync progress.
  @JsonKey(name: r'sync', required: true, includeIfNull: false)
  final SyncStatus sync_;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryState &&
          other.counts == counts &&
          other.error == error &&
          other.filter == filter &&
          other.lastSynced == lastSynced &&
          other.libraries == libraries &&
          other.outboxPending == outboxPending &&
          other.sync_ == sync_;

  @override
  int get hashCode =>
      counts.hashCode +
      (error == null ? 0 : error.hashCode) +
      (filter == null ? 0 : filter.hashCode) +
      (lastSynced == null ? 0 : lastSynced.hashCode) +
      libraries.hashCode +
      outboxPending.hashCode +
      sync_.hashCode;

  factory LibraryState.fromJson(Map<String, dynamic> json) =>
      _$LibraryStateFromJson(json);

  Map<String, dynamic> toJson() => _$LibraryStateToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
