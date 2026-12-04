//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source_one_of.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSourceOneOf {
  /// Returns a new [QueueSourceOneOf] instance.
  QueueSourceOneOf({required this.id, required this.type});

  /// Album id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final QueueSourceOneOfTypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSourceOneOf && other.id == id && other.type == type;

  @override
  int get hashCode => id.hashCode + type.hashCode;

  factory QueueSourceOneOf.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceOneOfFromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceOneOfToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueueSourceOneOfTypeEnum {
  @JsonValue(r'album')
  album(r'album');

  const QueueSourceOneOfTypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
