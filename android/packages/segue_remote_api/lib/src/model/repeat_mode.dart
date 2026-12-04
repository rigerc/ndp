//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// What happens at the end of a track or of the queue. Open enum.
enum RepeatMode {
  /// What happens at the end of a track or of the queue. Open enum.
  @JsonValue(r'off')
  off(r'off'),

  /// What happens at the end of a track or of the queue. Open enum.
  @JsonValue(r'all')
  all(r'all'),

  /// What happens at the end of a track or of the queue. Open enum.
  @JsonValue(r'one')
  one(r'one');

  const RepeatMode(this.value);

  final String value;

  @override
  String toString() => value;
}
