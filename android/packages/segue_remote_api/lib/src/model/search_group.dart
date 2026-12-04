//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// Which groups to search. Open enum on the response side only: unknown request values are rejected with 422.
enum SearchGroup {
  /// Which groups to search. Open enum on the response side only: unknown request values are rejected with 422.
  @JsonValue(r'all')
  all(r'all'),

  /// Which groups to search. Open enum on the response side only: unknown request values are rejected with 422.
  @JsonValue(r'songs')
  songs(r'songs'),

  /// Which groups to search. Open enum on the response side only: unknown request values are rejected with 422.
  @JsonValue(r'albums')
  albums(r'albums'),

  /// Which groups to search. Open enum on the response side only: unknown request values are rejected with 422.
  @JsonValue(r'artists')
  artists(r'artists'),

  /// Which groups to search. Open enum on the response side only: unknown request values are rejected with 422.
  @JsonValue(r'playlists')
  playlists(r'playlists');

  const SearchGroup(this.value);

  final String value;

  @override
  String toString() => value;
}
