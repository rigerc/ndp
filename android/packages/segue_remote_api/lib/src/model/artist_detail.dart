//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/album_info.dart';
import 'package:segue_remote_api/src/model/artist_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'artist_detail.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ArtistDetail {
  /// Returns a new [ArtistDetail] instance.
  ArtistDetail({required this.albums, required this.artist});

  /// Their albums, newest release first.
  @JsonKey(name: r'albums', required: true, includeIfNull: false)
  final List<AlbumInfo> albums;

  /// The artist.
  @JsonKey(name: r'artist', required: true, includeIfNull: false)
  final ArtistInfo artist;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ArtistDetail && other.albums == albums && other.artist == artist;

  @override
  int get hashCode => albums.hashCode + artist.hashCode;

  factory ArtistDetail.fromJson(Map<String, dynamic> json) =>
      _$ArtistDetailFromJson(json);

  Map<String, dynamic> toJson() => _$ArtistDetailToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
