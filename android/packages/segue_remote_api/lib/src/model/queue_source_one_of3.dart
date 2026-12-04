//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source_one_of3.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSourceOneOf3 {
  /// Returns a new [QueueSourceOneOf3] instance.
  QueueSourceOneOf3({required this.id, required this.type});

  /// Artist id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final QueueSourceOneOf3TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSourceOneOf3 && other.id == id && other.type == type;

  @override
  int get hashCode => id.hashCode + type.hashCode;

  factory QueueSourceOneOf3.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceOneOf3FromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceOneOf3ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueueSourceOneOf3TypeEnum {
  @JsonValue(r'artist')
  artist(r'artist');

  const QueueSourceOneOf3TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
