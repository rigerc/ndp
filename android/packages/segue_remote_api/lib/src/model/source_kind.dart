//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// What kind of thing filled the queue. Open enum.
enum SourceKind {
  /// What kind of thing filled the queue. Open enum.
  @JsonValue(r'album')
  album(r'album'),

  /// What kind of thing filled the queue. Open enum.
  @JsonValue(r'playlist')
  playlist(r'playlist'),

  /// What kind of thing filled the queue. Open enum.
  @JsonValue(r'smartPlaylist')
  smartPlaylist(r'smartPlaylist'),

  /// What kind of thing filled the queue. Open enum.
  @JsonValue(r'songs')
  songs(r'songs'),

  /// What kind of thing filled the queue. Open enum.
  @JsonValue(r'artist')
  artist(r'artist'),

  /// What kind of thing filled the queue. Open enum.
  @JsonValue(r'restored')
  restored(r'restored');

  const SourceKind(this.value);

  final String value;

  @override
  String toString() => value;
}
