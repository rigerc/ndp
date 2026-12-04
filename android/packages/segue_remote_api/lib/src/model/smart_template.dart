//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'smart_template.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SmartTemplate {
  /// Returns a new [SmartTemplate] instance.
  SmartTemplate({required this.criteria, required this.id, required this.name});

  /// Its rules.
  @JsonKey(name: r'criteria', required: true, includeIfNull: false)
  final Object criteria;

  /// A stable id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  /// The name to show.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SmartTemplate &&
          other.criteria == criteria &&
          other.id == id &&
          other.name == name;

  @override
  int get hashCode => criteria.hashCode + id.hashCode + name.hashCode;

  factory SmartTemplate.fromJson(Map<String, dynamic> json) =>
      _$SmartTemplateFromJson(json);

  Map<String, dynamic> toJson() => _$SmartTemplateToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
