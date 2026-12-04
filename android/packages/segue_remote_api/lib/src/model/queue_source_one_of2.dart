//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source_one_of2.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSourceOneOf2 {
  /// Returns a new [QueueSourceOneOf2] instance.
  QueueSourceOneOf2({required this.id, required this.type});

  /// Playlist id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final QueueSourceOneOf2TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSourceOneOf2 && other.id == id && other.type == type;

  @override
  int get hashCode => id.hashCode + type.hashCode;

  factory QueueSourceOneOf2.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceOneOf2FromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceOneOf2ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueueSourceOneOf2TypeEnum {
  @JsonValue(r'smartPlaylist')
  smartPlaylist(r'smartPlaylist');

  const QueueSourceOneOf2TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
