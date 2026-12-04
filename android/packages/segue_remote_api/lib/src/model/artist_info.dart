//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'artist_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ArtistInfo {
  /// Returns a new [ArtistInfo] instance.
  ArtistInfo({
    required this.albumCount,

    this.coverId,

    required this.id,

    required this.loved,

    required this.name,

    required this.songCount,
  });

  /// Number of albums.
  @JsonKey(name: r'albumCount', required: true, includeIfNull: false)
  final int albumCount;

  /// Id for `GET /artwork/{id}`.
  @JsonKey(name: r'coverId', required: false, includeIfNull: false)
  final String? coverId;

  /// Server artist id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// Whether the artist is loved.
  @JsonKey(name: r'loved', required: true, includeIfNull: false)
  final bool loved;

  /// Name.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// Number of songs.
  @JsonKey(name: r'songCount', required: true, includeIfNull: false)
  final int songCount;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ArtistInfo &&
          other.albumCount == albumCount &&
          other.coverId == coverId &&
          other.id == id &&
          other.loved == loved &&
          other.name == name &&
          other.songCount == songCount;

  @override
  int get hashCode =>
      albumCount.hashCode +
      (coverId == null ? 0 : coverId.hashCode) +
      id.hashCode +
      loved.hashCode +
      name.hashCode +
      songCount.hashCode;

  factory ArtistInfo.fromJson(Map<String, dynamic> json) =>
      _$ArtistInfoFromJson(json);

  Map<String, dynamic> toJson() => _$ArtistInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
