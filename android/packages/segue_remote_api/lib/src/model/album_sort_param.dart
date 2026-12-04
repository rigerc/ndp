//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// How to sort albums.
enum AlbumSortParam {
  /// How to sort albums.
  @JsonValue(r'recentlyAdded')
  recentlyAdded(r'recentlyAdded'),

  /// How to sort albums.
  @JsonValue(r'title')
  title(r'title'),

  /// How to sort albums.
  @JsonValue(r'year')
  year(r'year'),

  /// How to sort albums.
  @JsonValue(r'artist')
  artist(r'artist');

  const AlbumSortParam(this.value);

  final String value;

  @override
  String toString() => value;
}
