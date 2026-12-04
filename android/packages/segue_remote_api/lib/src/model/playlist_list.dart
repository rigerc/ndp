//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/playlist_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'playlist_list.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PlaylistList {
  /// Returns a new [PlaylistList] instance.
  PlaylistList({required this.items});

  /// All playlists, by name.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<PlaylistInfo> items;

  @override
  bool operator ==(Object other) =>
      identical(this, other) || other is PlaylistList && other.items == items;

  @override
  int get hashCode => items.hashCode;

  factory PlaylistList.fromJson(Map<String, dynamic> json) =>
      _$PlaylistListFromJson(json);

  Map<String, dynamic> toJson() => _$PlaylistListToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
