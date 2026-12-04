//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source_one_of1.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSourceOneOf1 {
  /// Returns a new [QueueSourceOneOf1] instance.
  QueueSourceOneOf1({required this.id, required this.type});

  /// Playlist id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final QueueSourceOneOf1TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSourceOneOf1 && other.id == id && other.type == type;

  @override
  int get hashCode => id.hashCode + type.hashCode;

  factory QueueSourceOneOf1.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceOneOf1FromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceOneOf1ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueueSourceOneOf1TypeEnum {
  @JsonValue(r'playlist')
  playlist(r'playlist');

  const QueueSourceOneOf1TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
