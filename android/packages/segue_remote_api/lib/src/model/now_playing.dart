//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/song_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'now_playing.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class NowPlaying {
  /// Returns a new [NowPlaying] instance.
  NowPlaying({this.coverId, this.queueUid, this.song});

  /// Its cover id.
  @JsonKey(name: r'coverId', required: false, includeIfNull: false)
  final String? coverId;

  /// The `uid` of the queue entry being played.
  // minimum: 0
  @JsonKey(name: r'queueUid', required: false, includeIfNull: false)
  final int? queueUid;

  /// The song.
  @JsonKey(name: r'song', required: false, includeIfNull: false)
  final SongInfo? song;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is NowPlaying &&
          other.coverId == coverId &&
          other.queueUid == queueUid &&
          other.song == song;

  @override
  int get hashCode =>
      (coverId == null ? 0 : coverId.hashCode) +
      (queueUid == null ? 0 : queueUid.hashCode) +
      (song == null ? 0 : song.hashCode);

  factory NowPlaying.fromJson(Map<String, dynamic> json) =>
      _$NowPlayingFromJson(json);

  Map<String, dynamic> toJson() => _$NowPlayingToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
