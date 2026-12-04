//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// Whether audio is advancing. Open enum.
enum PlayStatus {
  /// Whether audio is advancing. Open enum.
  @JsonValue(r'playing')
  playing(r'playing'),

  /// Whether audio is advancing. Open enum.
  @JsonValue(r'paused')
  paused(r'paused'),

  /// Whether audio is advancing. Open enum.
  @JsonValue(r'stopped')
  stopped(r'stopped');

  const PlayStatus(this.value);

  final String value;

  @override
  String toString() => value;
}
