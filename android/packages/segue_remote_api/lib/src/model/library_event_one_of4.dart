//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event_one_of4.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEventOneOf4 {
  /// Returns a new [LibraryEventOneOf4] instance.
  LibraryEventOneOf4({required this.id, required this.type});

  /// The song id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventOneOf4TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEventOneOf4 && other.id == id && other.type == type;

  @override
  int get hashCode => id.hashCode + type.hashCode;

  factory LibraryEventOneOf4.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventOneOf4FromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventOneOf4ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventOneOf4TypeEnum {
  @JsonValue(r'songChanged')
  songChanged(r'songChanged');

  const LibraryEventOneOf4TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
