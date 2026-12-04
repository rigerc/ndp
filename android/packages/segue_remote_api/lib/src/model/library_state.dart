//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/load_status.dart';
import 'package:segue_remote_api/src/model/library_info.dart';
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

    required this.libraries,

    required this.load,

    this.loadedAt,
  });

  /// Row counts.
  @JsonKey(name: r'counts', required: true, includeIfNull: false)
  final CountsInfo counts;

  /// The last load error, when it failed.
  @JsonKey(name: r'error', required: false, includeIfNull: false)
  final String? error;

  /// Library ids the desktop currently shows; `null` is all.
  @JsonKey(name: r'filter', required: false, includeIfNull: false)
  final List<int>? filter;

  /// Libraries on the server.
  @JsonKey(name: r'libraries', required: true, includeIfNull: false)
  final List<LibraryInfo> libraries;

  /// Load progress.
  @JsonKey(name: r'load', required: true, includeIfNull: false)
  final LoadStatus load;

  /// When the last load finished (ISO-8601); `null` until the catalog is loaded. Library routes answer `libraryNotLoaded` while it is `null`.
  @JsonKey(name: r'loadedAt', required: false, includeIfNull: false)
  final String? loadedAt;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryState &&
          other.counts == counts &&
          other.error == error &&
          other.filter == filter &&
          other.libraries == libraries &&
          other.load == load &&
          other.loadedAt == loadedAt;

  @override
  int get hashCode =>
      counts.hashCode +
      (error == null ? 0 : error.hashCode) +
      (filter == null ? 0 : filter.hashCode) +
      libraries.hashCode +
      load.hashCode +
      (loadedAt == null ? 0 : loadedAt.hashCode);

  factory LibraryState.fromJson(Map<String, dynamic> json) =>
      _$LibraryStateFromJson(json);

  Map<String, dynamic> toJson() => _$LibraryStateToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
