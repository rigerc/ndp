//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'song_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SongInfo {
  /// Returns a new [SongInfo] instance.
  SongInfo({
    this.album,

    this.albumArtist,

    this.albumId,

    this.artist,

    this.artistId,

    this.bitDepth,

    this.bitrate,

    this.channels,

    this.coverId,

    this.disc,

    this.durationMs,

    this.genre,

    required this.id,

    required this.loved,

    required this.playCount,

    required this.rating,

    this.sampleRate,

    this.suffix,

    required this.title,

    this.track,

    this.year,
  });

  /// Album name.
  @JsonKey(name: r'album', required: false, includeIfNull: false)
  final String? album;

  /// Album artist name.
  @JsonKey(name: r'albumArtist', required: false, includeIfNull: false)
  final String? albumArtist;

  /// Album id.
  @JsonKey(name: r'albumId', required: false, includeIfNull: false)
  final String? albumId;

  /// Artist name.
  @JsonKey(name: r'artist', required: false, includeIfNull: false)
  final String? artist;

  /// Artist id.
  @JsonKey(name: r'artistId', required: false, includeIfNull: false)
  final String? artistId;

  /// Bit depth.
  @JsonKey(name: r'bitDepth', required: false, includeIfNull: false)
  final int? bitDepth;

  /// Bitrate in kbit/s.
  @JsonKey(name: r'bitrate', required: false, includeIfNull: false)
  final int? bitrate;

  /// Channel count.
  @JsonKey(name: r'channels', required: false, includeIfNull: false)
  final int? channels;

  /// Id for `GET /artwork/{id}`.
  @JsonKey(name: r'coverId', required: false, includeIfNull: false)
  final String? coverId;

  /// Disc number.
  @JsonKey(name: r'disc', required: false, includeIfNull: false)
  final int? disc;

  /// Length in milliseconds.
  // minimum: 0
  @JsonKey(name: r'durationMs', required: false, includeIfNull: false)
  final int? durationMs;

  /// Genre.
  @JsonKey(name: r'genre', required: false, includeIfNull: false)
  final String? genre;

  /// Server song id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// Whether the song is loved.
  @JsonKey(name: r'loved', required: true, includeIfNull: false)
  final bool loved;

  /// Number of plays.
  @JsonKey(name: r'playCount', required: true, includeIfNull: false)
  final int playCount;

  /// Rating 0 to 5.
  @JsonKey(name: r'rating', required: true, includeIfNull: false)
  final int rating;

  /// Sample rate in Hz.
  @JsonKey(name: r'sampleRate', required: false, includeIfNull: false)
  final int? sampleRate;

  /// File suffix such as `flac`.
  @JsonKey(name: r'suffix', required: false, includeIfNull: false)
  final String? suffix;

  /// Title.
  @JsonKey(name: r'title', required: true, includeIfNull: false)
  final String title;

  /// Track number.
  @JsonKey(name: r'track', required: false, includeIfNull: false)
  final int? track;

  /// Year.
  @JsonKey(name: r'year', required: false, includeIfNull: false)
  final int? year;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SongInfo &&
          other.album == album &&
          other.albumArtist == albumArtist &&
          other.albumId == albumId &&
          other.artist == artist &&
          other.artistId == artistId &&
          other.bitDepth == bitDepth &&
          other.bitrate == bitrate &&
          other.channels == channels &&
          other.coverId == coverId &&
          other.disc == disc &&
          other.durationMs == durationMs &&
          other.genre == genre &&
          other.id == id &&
          other.loved == loved &&
          other.playCount == playCount &&
          other.rating == rating &&
          other.sampleRate == sampleRate &&
          other.suffix == suffix &&
          other.title == title &&
          other.track == track &&
          other.year == year;

  @override
  int get hashCode =>
      (album == null ? 0 : album.hashCode) +
      (albumArtist == null ? 0 : albumArtist.hashCode) +
      (albumId == null ? 0 : albumId.hashCode) +
      (artist == null ? 0 : artist.hashCode) +
      (artistId == null ? 0 : artistId.hashCode) +
      (bitDepth == null ? 0 : bitDepth.hashCode) +
      (bitrate == null ? 0 : bitrate.hashCode) +
      (channels == null ? 0 : channels.hashCode) +
      (coverId == null ? 0 : coverId.hashCode) +
      (disc == null ? 0 : disc.hashCode) +
      (durationMs == null ? 0 : durationMs.hashCode) +
      (genre == null ? 0 : genre.hashCode) +
      id.hashCode +
      loved.hashCode +
      playCount.hashCode +
      rating.hashCode +
      (sampleRate == null ? 0 : sampleRate.hashCode) +
      (suffix == null ? 0 : suffix.hashCode) +
      title.hashCode +
      (track == null ? 0 : track.hashCode) +
      (year == null ? 0 : year.hashCode);

  factory SongInfo.fromJson(Map<String, dynamic> json) =>
      _$SongInfoFromJson(json);

  Map<String, dynamic> toJson() => _$SongInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
