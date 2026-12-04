//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_item.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueItem {
  /// Returns a new [QueueItem] instance.
  QueueItem({
    this.album,

    this.artist,

    this.coverId,

    this.durationMs,

    required this.songId,

    required this.title,

    required this.uid,
  });

  /// Album name.
  @JsonKey(name: r'album', required: false, includeIfNull: false)
  final String? album;

  /// Artist name.
  @JsonKey(name: r'artist', required: false, includeIfNull: false)
  final String? artist;

  /// Id for `GET /artwork/{id}`.
  @JsonKey(name: r'coverId', required: false, includeIfNull: false)
  final String? coverId;

  /// Length in milliseconds.
  // minimum: 0
  @JsonKey(name: r'durationMs', required: false, includeIfNull: false)
  final int? durationMs;

  /// Server song id.
  @JsonKey(name: r'songId', required: true, includeIfNull: false)
  final String songId;

  /// Title.
  @JsonKey(name: r'title', required: true, includeIfNull: false)
  final String title;

  /// Unique id of this entry; stable while it stays in the queue.
  // minimum: 0
  @JsonKey(name: r'uid', required: true, includeIfNull: false)
  final int uid;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueItem &&
          other.album == album &&
          other.artist == artist &&
          other.coverId == coverId &&
          other.durationMs == durationMs &&
          other.songId == songId &&
          other.title == title &&
          other.uid == uid;

  @override
  int get hashCode =>
      (album == null ? 0 : album.hashCode) +
      (artist == null ? 0 : artist.hashCode) +
      (coverId == null ? 0 : coverId.hashCode) +
      (durationMs == null ? 0 : durationMs.hashCode) +
      songId.hashCode +
      title.hashCode +
      uid.hashCode;

  factory QueueItem.fromJson(Map<String, dynamic> json) =>
      _$QueueItemFromJson(json);

  Map<String, dynamic> toJson() => _$QueueItemToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
