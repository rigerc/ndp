//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'smart_field.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SmartField {
  /// Returns a new [SmartField] instance.
  SmartField({
    required this.group,

    required this.label,

    required this.name,

    required this.valueType,
  });

  /// The picker group to list it under. Open. Fields of one group are adjacent; groups come in picker order.
  @JsonKey(name: r'group', required: true, includeIfNull: false)
  final String group;

  /// The name to show.
  @JsonKey(name: r'label', required: true, includeIfNull: false)
  final String label;

  /// The name used in rules, lower case.
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// The kind of value: `text`, `number`, `date`, `boolean`, `rating` or `playlist`. Open; treat unknown values like `text`.
  @JsonKey(name: r'valueType', required: true, includeIfNull: false)
  final String valueType;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SmartField &&
          other.group == group &&
          other.label == label &&
          other.name == name &&
          other.valueType == valueType;

  @override
  int get hashCode =>
      group.hashCode + label.hashCode + name.hashCode + valueType.hashCode;

  factory SmartField.fromJson(Map<String, dynamic> json) =>
      _$SmartFieldFromJson(json);

  Map<String, dynamic> toJson() => _$SmartFieldToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
