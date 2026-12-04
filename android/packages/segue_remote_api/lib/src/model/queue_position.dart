//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// Where `POST /queue/items` puts the songs. Open enum.
enum QueuePosition {
  /// Where `POST /queue/items` puts the songs. Open enum.
  @JsonValue(r'next')
  next(r'next'),

  /// Where `POST /queue/items` puts the songs. Open enum.
  @JsonValue(r'last')
  last(r'last');

  const QueuePosition(this.value);

  final String value;

  @override
  String toString() => value;
}
