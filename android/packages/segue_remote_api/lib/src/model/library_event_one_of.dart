//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event_one_of.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEventOneOf {
  /// Returns a new [LibraryEventOneOf] instance.
  LibraryEventOneOf({required this.mode, required this.type});

  /// `full` or `incremental`.
  @JsonKey(name: r'mode', required: true, includeIfNull: false)
  final String mode;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventOneOfTypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEventOneOf && other.mode == mode && other.type == type;

  @override
  int get hashCode => mode.hashCode + type.hashCode;

  factory LibraryEventOneOf.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventOneOfFromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventOneOfToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventOneOfTypeEnum {
  @JsonValue(r'syncStarted')
  syncStarted(r'syncStarted');

  const LibraryEventOneOfTypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
