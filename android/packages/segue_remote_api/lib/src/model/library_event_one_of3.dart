//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event_one_of3.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEventOneOf3 {
  /// Returns a new [LibraryEventOneOf3] instance.
  LibraryEventOneOf3({required this.type});

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventOneOf3TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEventOneOf3 && other.type == type;

  @override
  int get hashCode => type.hashCode;

  factory LibraryEventOneOf3.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventOneOf3FromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventOneOf3ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventOneOf3TypeEnum {
  @JsonValue(r'playlistsChanged')
  playlistsChanged(r'playlistsChanged');

  const LibraryEventOneOf3TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
