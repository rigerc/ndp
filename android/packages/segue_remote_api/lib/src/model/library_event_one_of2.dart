//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event_one_of2.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEventOneOf2 {
  /// Returns a new [LibraryEventOneOf2] instance.
  LibraryEventOneOf2({
    required this.albums,

    this.error,

    required this.mode,

    required this.ok,

    required this.pruned,

    required this.songs,

    required this.type,
  });

  /// Albums written.
  // minimum: 0
  @JsonKey(name: r'albums', required: true, includeIfNull: false)
  final int albums;

  /// The error message when it failed.
  @JsonKey(name: r'error', required: false, includeIfNull: false)
  final String? error;

  /// The mode that ran.
  @JsonKey(name: r'mode', required: true, includeIfNull: false)
  final String mode;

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

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventOneOf2TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEventOneOf2 &&
          other.albums == albums &&
          other.error == error &&
          other.mode == mode &&
          other.ok == ok &&
          other.pruned == pruned &&
          other.songs == songs &&
          other.type == type;

  @override
  int get hashCode =>
      albums.hashCode +
      (error == null ? 0 : error.hashCode) +
      mode.hashCode +
      ok.hashCode +
      pruned.hashCode +
      songs.hashCode +
      type.hashCode;

  factory LibraryEventOneOf2.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventOneOf2FromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventOneOf2ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventOneOf2TypeEnum {
  @JsonValue(r'syncFinished')
  syncFinished(r'syncFinished');

  const LibraryEventOneOf2TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
