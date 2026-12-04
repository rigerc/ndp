//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'album_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class AlbumInfo {
  /// Returns a new [AlbumInfo] instance.
  AlbumInfo({
    this.artist,

    this.artistId,

    this.coverId,

    required this.durationMs,

    this.genre,

    required this.id,

    required this.loved,

    required this.name,

    required this.rating,

    required this.songCount,

    this.year,
  });

  /// Artist name.
  @JsonKey(name: r'artist', required: false, includeIfNull: false)
  final String? artist;

  /// Artist id.
  @JsonKey(name: r'artistId', required: false, includeIfNull: false)
  final String? artistId;

  /// Id for `GET /artwork/{id}`.
  @JsonKey(name: r'coverId', required: false, includeIfNull: false)
  final String? coverId;

  /// Total length in milliseconds.
  // minimum: 0
  @JsonKey(name: r'durationMs', required: true, includeIfNull: false)
  final int durationMs;

  /// Genre.
  @JsonKey(name: r'genre', required: false, includeIfNull: false)
  final String? genre;

  /// Server album id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// Whether the album is loved.
  @JsonKey(name: r'loved', required: true, includeIfNull: false)
  final bool loved;

  /// Album name.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// Rating 0 to 5.
  @JsonKey(name: r'rating', required: true, includeIfNull: false)
  final int rating;

  /// Number of songs.
  @JsonKey(name: r'songCount', required: true, includeIfNull: false)
  final int songCount;

  /// Release year.
  @JsonKey(name: r'year', required: false, includeIfNull: false)
  final int? year;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AlbumInfo &&
          other.artist == artist &&
          other.artistId == artistId &&
          other.coverId == coverId &&
          other.durationMs == durationMs &&
          other.genre == genre &&
          other.id == id &&
          other.loved == loved &&
          other.name == name &&
          other.rating == rating &&
          other.songCount == songCount &&
          other.year == year;

  @override
  int get hashCode =>
      (artist == null ? 0 : artist.hashCode) +
      (artistId == null ? 0 : artistId.hashCode) +
      (coverId == null ? 0 : coverId.hashCode) +
      durationMs.hashCode +
      (genre == null ? 0 : genre.hashCode) +
      id.hashCode +
      loved.hashCode +
      name.hashCode +
      rating.hashCode +
      songCount.hashCode +
      (year == null ? 0 : year.hashCode);

  factory AlbumInfo.fromJson(Map<String, dynamic> json) =>
      _$AlbumInfoFromJson(json);

  Map<String, dynamic> toJson() => _$AlbumInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
