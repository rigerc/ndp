//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/playlist_info.dart';
import 'package:segue_remote_api/src/model/album_info.dart';
import 'package:segue_remote_api/src/model/artist_info.dart';
import 'package:segue_remote_api/src/model/song_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'search_response.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SearchResponse {
  /// Returns a new [SearchResponse] instance.
  SearchResponse({
    required this.albums,

    required this.artists,

    required this.playlists,

    required this.songs,
  });

  /// Matching albums.
  @JsonKey(name: r'albums', required: true, includeIfNull: false)
  final List<AlbumInfo> albums;

  /// Matching artists.
  @JsonKey(name: r'artists', required: true, includeIfNull: false)
  final List<ArtistInfo> artists;

  /// Matching playlists.
  @JsonKey(name: r'playlists', required: true, includeIfNull: false)
  final List<PlaylistInfo> playlists;

  /// Matching songs.
  @JsonKey(name: r'songs', required: true, includeIfNull: false)
  final List<SongInfo> songs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SearchResponse &&
          other.albums == albums &&
          other.artists == artists &&
          other.playlists == playlists &&
          other.songs == songs;

  @override
  int get hashCode =>
      albums.hashCode + artists.hashCode + playlists.hashCode + songs.hashCode;

  factory SearchResponse.fromJson(Map<String, dynamic> json) =>
      _$SearchResponseFromJson(json);

  Map<String, dynamic> toJson() => _$SearchResponseToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
