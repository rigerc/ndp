//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'counts_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class CountsInfo {
  /// Returns a new [CountsInfo] instance.
  CountsInfo({
    required this.albums,

    required this.artists,

    required this.playlists,

    required this.songs,
  });

  /// Albums.
  @JsonKey(name: r'albums', required: true, includeIfNull: false)
  final int albums;

  /// Artists.
  @JsonKey(name: r'artists', required: true, includeIfNull: false)
  final int artists;

  /// Playlists.
  @JsonKey(name: r'playlists', required: true, includeIfNull: false)
  final int playlists;

  /// Songs.
  @JsonKey(name: r'songs', required: true, includeIfNull: false)
  final int songs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is CountsInfo &&
          other.albums == albums &&
          other.artists == artists &&
          other.playlists == playlists &&
          other.songs == songs;

  @override
  int get hashCode =>
      albums.hashCode + artists.hashCode + playlists.hashCode + songs.hashCode;

  factory CountsInfo.fromJson(Map<String, dynamic> json) =>
      _$CountsInfoFromJson(json);

  Map<String, dynamic> toJson() => _$CountsInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
