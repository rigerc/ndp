//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/album_info.dart';
import 'package:segue_remote_api/src/model/song_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'album_detail.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class AlbumDetail {
  /// Returns a new [AlbumDetail] instance.
  AlbumDetail({required this.album, required this.songs});

  /// The album.
  @JsonKey(name: r'album', required: true, includeIfNull: false)
  final AlbumInfo album;

  /// Its songs in disc and track order.
  @JsonKey(name: r'songs', required: true, includeIfNull: false)
  final List<SongInfo> songs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AlbumDetail && other.album == album && other.songs == songs;

  @override
  int get hashCode => album.hashCode + songs.hashCode;

  factory AlbumDetail.fromJson(Map<String, dynamic> json) =>
      _$AlbumDetailFromJson(json);

  Map<String, dynamic> toJson() => _$AlbumDetailToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
