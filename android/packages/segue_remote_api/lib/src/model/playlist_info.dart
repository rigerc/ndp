//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'playlist_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PlaylistInfo {
  /// Returns a new [PlaylistInfo] instance.
  PlaylistInfo({
    required this.durationMs,

    required this.id,

    required this.name,

    this.owner,

    required this.public,

    required this.smart,

    required this.songCount,
  });

  /// Total length in milliseconds.
  // minimum: 0
  @JsonKey(name: r'durationMs', required: true, includeIfNull: false)
  final int durationMs;

  /// Server playlist id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// Name.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// Owner user name.
  @JsonKey(name: r'owner', required: false, includeIfNull: false)
  final String? owner;

  /// Visible to other users.
  @JsonKey(name: r'public', required: true, includeIfNull: false)
  final bool public;

  /// Whether the playlist is made of rules.
  @JsonKey(name: r'smart', required: true, includeIfNull: false)
  final bool smart;

  /// Number of songs.
  @JsonKey(name: r'songCount', required: true, includeIfNull: false)
  final int songCount;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PlaylistInfo &&
          other.durationMs == durationMs &&
          other.id == id &&
          other.name == name &&
          other.owner == owner &&
          other.public == public &&
          other.smart == smart &&
          other.songCount == songCount;

  @override
  int get hashCode =>
      durationMs.hashCode +
      id.hashCode +
      name.hashCode +
      (owner == null ? 0 : owner.hashCode) +
      public.hashCode +
      smart.hashCode +
      songCount.hashCode;

  factory PlaylistInfo.fromJson(Map<String, dynamic> json) =>
      _$PlaylistInfoFromJson(json);

  Map<String, dynamic> toJson() => _$PlaylistInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
