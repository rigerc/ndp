//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:json_annotation/json_annotation.dart';

/// Sort direction.
enum OrderParam {
  /// Sort direction.
  @JsonValue(r'asc')
  asc(r'asc'),

  /// Sort direction.
  @JsonValue(r'desc')
  desc(r'desc');

  const OrderParam(this.value);

  final String value;

  @override
  String toString() => value;
}
