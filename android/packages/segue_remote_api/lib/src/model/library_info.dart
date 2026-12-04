//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryInfo {
  /// Returns a new [LibraryInfo] instance.
  LibraryInfo({required this.id, required this.name});

  /// Library id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final int id;

  /// Name.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryInfo && other.id == id && other.name == name;

  @override
  int get hashCode => id.hashCode + name.hashCode;

  factory LibraryInfo.fromJson(Map<String, dynamic> json) =>
      _$LibraryInfoFromJson(json);

  Map<String, dynamic> toJson() => _$LibraryInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
