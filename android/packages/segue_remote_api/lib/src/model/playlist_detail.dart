//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/playlist_info.dart';
import 'package:segue_remote_api/src/model/song_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'playlist_detail.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PlaylistDetail {
  /// Returns a new [PlaylistDetail] instance.
  PlaylistDetail({
    required this.playlist,

    this.rules,

    required this.smart,

    required this.songs,
  });

  /// The playlist.
  @JsonKey(name: r'playlist', required: true, includeIfNull: false)
  final PlaylistInfo playlist;

  /// The smart playlist's rules, exactly as Navidrome stores them (a JSON object with `all` or `any`, `sort`, `order`, `limit`). Read-only on the phone in v1. `null` for regular playlists.
  @JsonKey(name: r'rules', required: false, includeIfNull: false)
  final Object? rules;

  /// Whether this is a smart playlist. `false` when the desktop cannot tell (see `features.smartPlaylistsReadOnly`).
  @JsonKey(name: r'smart', required: true, includeIfNull: false)
  final bool smart;

  /// Its songs in order, as last synced.
  @JsonKey(name: r'songs', required: true, includeIfNull: false)
  final List<SongInfo> songs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PlaylistDetail &&
          other.playlist == playlist &&
          other.rules == rules &&
          other.smart == smart &&
          other.songs == songs;

  @override
  int get hashCode =>
      playlist.hashCode +
      (rules == null ? 0 : rules.hashCode) +
      smart.hashCode +
      songs.hashCode;

  factory PlaylistDetail.fromJson(Map<String, dynamic> json) =>
      _$PlaylistDetailFromJson(json);

  Map<String, dynamic> toJson() => _$PlaylistDetailToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
