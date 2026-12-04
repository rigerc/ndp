//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/library_event_one_of3.dart';
import 'package:segue_remote_api/src/model/library_event_one_of5.dart';
import 'package:segue_remote_api/src/model/library_event_one_of2.dart';
import 'package:segue_remote_api/src/model/library_event_one_of.dart';
import 'package:segue_remote_api/src/model/library_event_one_of4.dart';
import 'package:segue_remote_api/src/model/library_event_one_of1.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEvent {
  /// Returns a new [LibraryEvent] instance.
  LibraryEvent({
    required this.mode,

    required this.type,

    required this.done,

    required this.phase,

    this.total,

    required this.albums,

    this.error,

    required this.ok,

    required this.pruned,

    required this.songs,

    required this.id,
  });

  /// The mode that ran.
  @JsonKey(name: r'mode', required: true, includeIfNull: false)
  final String mode;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventTypeEnum type;

  /// Items done in this phase.
  // minimum: 0
  @JsonKey(name: r'done', required: true, includeIfNull: false)
  final int done;

  /// Current phase.
  @JsonKey(name: r'phase', required: true, includeIfNull: false)
  final String phase;

  /// Items expected, when known.
  // minimum: 0
  @JsonKey(name: r'total', required: false, includeIfNull: false)
  final int? total;

  /// Albums written.
  // minimum: 0
  @JsonKey(name: r'albums', required: true, includeIfNull: false)
  final int albums;

  /// The error message when it failed.
  @JsonKey(name: r'error', required: false, includeIfNull: false)
  final String? error;

  /// Whether it succeeded.
  @JsonKey(name: r'ok', required: true, includeIfNull: false)
  final bool ok;

  /// Songs marked missing.
  // minimum: 0
  @JsonKey(name: r'pruned', required: true, includeIfNull: false)
  final int pruned;

  /// Songs written.
  // minimum: 0
  @JsonKey(name: r'songs', required: true, includeIfNull: false)
  final int songs;

  /// The song id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEvent &&
          other.mode == mode &&
          other.type == type &&
          other.done == done &&
          other.phase == phase &&
          other.total == total &&
          other.albums == albums &&
          other.error == error &&
          other.ok == ok &&
          other.pruned == pruned &&
          other.songs == songs &&
          other.id == id;

  @override
  int get hashCode =>
      mode.hashCode +
      type.hashCode +
      done.hashCode +
      phase.hashCode +
      total.hashCode +
      albums.hashCode +
      error.hashCode +
      ok.hashCode +
      pruned.hashCode +
      songs.hashCode +
      id.hashCode;

  factory LibraryEvent.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventFromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventTypeEnum {
  @JsonValue(r'syncStarted')
  syncStarted(r'syncStarted'),
  @JsonValue(r'syncProgress')
  syncProgress(r'syncProgress'),
  @JsonValue(r'syncFinished')
  syncFinished(r'syncFinished'),
  @JsonValue(r'playlistsChanged')
  playlistsChanged(r'playlistsChanged'),
  @JsonValue(r'songChanged')
  songChanged(r'songChanged'),
  @JsonValue(r'filterChanged')
  filterChanged(r'filterChanged');

  const LibraryEventTypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
