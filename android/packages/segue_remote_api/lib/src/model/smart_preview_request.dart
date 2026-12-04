//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'smart_preview_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SmartPreviewRequest {
  /// Returns a new [SmartPreviewRequest] instance.
  SmartPreviewRequest({required this.criteria});

  /// The rules, as Navidrome stores them: an object with `all` or `any`, and optionally `sort`, `order`, `limit` or `limitPercent`.
  @JsonKey(name: r'criteria', required: true, includeIfNull: false)
  final Object criteria;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SmartPreviewRequest && other.criteria == criteria;

  @override
  int get hashCode => criteria.hashCode;

  factory SmartPreviewRequest.fromJson(Map<String, dynamic> json) =>
      _$SmartPreviewRequestFromJson(json);

  Map<String, dynamic> toJson() => _$SmartPreviewRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
