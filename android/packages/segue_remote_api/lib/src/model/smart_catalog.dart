//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/smart_template.dart';
import 'package:segue_remote_api/src/model/smart_field.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'smart_catalog.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SmartCatalog {
  /// Returns a new [SmartCatalog] instance.
  SmartCatalog({
    required this.fields,

    required this.operators,

    required this.templates,
  });

  /// Every field Segue knows, in picker order. Rules may also use custom tag names, which count as text.
  @JsonKey(name: r'fields', required: true, includeIfNull: false)
  final List<SmartField> fields;

  /// For each value type, the operators to offer (`is`, `contains`, `inTheRange`, ...). Open.
  @JsonKey(name: r'operators', required: true, includeIfNull: false)
  final Map<String, List<String>> operators;

  /// Starting points.
  @JsonKey(name: r'templates', required: true, includeIfNull: false)
  final List<SmartTemplate> templates;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SmartCatalog &&
          other.fields == fields &&
          other.operators == operators &&
          other.templates == templates;

  @override
  int get hashCode => fields.hashCode + operators.hashCode + templates.hashCode;

  factory SmartCatalog.fromJson(Map<String, dynamic> json) =>
      _$SmartCatalogFromJson(json);

  Map<String, dynamic> toJson() => _$SmartCatalogToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
