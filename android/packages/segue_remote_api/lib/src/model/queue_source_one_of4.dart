//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source_one_of4.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSourceOneOf4 {
  /// Returns a new [QueueSourceOneOf4] instance.
  QueueSourceOneOf4({required this.ids, this.name, required this.type});

  /// Song ids in play order (1 to 5000).
  @JsonKey(name: r'ids', required: true, includeIfNull: false)
  final List<String> ids;

  /// A name for the \"Playing from\" line.
  @JsonKey(name: r'name', required: false, includeIfNull: false)
  final String? name;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final QueueSourceOneOf4TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSourceOneOf4 &&
          other.ids == ids &&
          other.name == name &&
          other.type == type;

  @override
  int get hashCode =>
      ids.hashCode + (name == null ? 0 : name.hashCode) + type.hashCode;

  factory QueueSourceOneOf4.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceOneOf4FromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceOneOf4ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueueSourceOneOf4TypeEnum {
  @JsonValue(r'songs')
  songs(r'songs');

  const QueueSourceOneOf4TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
