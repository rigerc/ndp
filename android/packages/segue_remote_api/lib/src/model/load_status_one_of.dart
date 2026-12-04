//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'load_status_one_of.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LoadStatusOneOf {
  /// Returns a new [LoadStatusOneOf] instance.
  LoadStatusOneOf({required this.status});

  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final LoadStatusOneOfStatusEnum status;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LoadStatusOneOf && other.status == status;

  @override
  int get hashCode => status.hashCode;

  factory LoadStatusOneOf.fromJson(Map<String, dynamic> json) =>
      _$LoadStatusOneOfFromJson(json);

  Map<String, dynamic> toJson() => _$LoadStatusOneOfToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LoadStatusOneOfStatusEnum {
  @JsonValue(r'idle')
  idle(r'idle');

  const LoadStatusOneOfStatusEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
