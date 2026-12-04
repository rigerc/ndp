//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event_one_of5.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEventOneOf5 {
  /// Returns a new [LibraryEventOneOf5] instance.
  LibraryEventOneOf5({required this.type});

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventOneOf5TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEventOneOf5 && other.type == type;

  @override
  int get hashCode => type.hashCode;

  factory LibraryEventOneOf5.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventOneOf5FromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventOneOf5ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventOneOf5TypeEnum {
  @JsonValue(r'filterChanged')
  filterChanged(r'filterChanged');

  const LibraryEventOneOf5TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
