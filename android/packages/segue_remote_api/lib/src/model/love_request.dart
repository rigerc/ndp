//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'love_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LoveRequest {
  /// Returns a new [LoveRequest] instance.
  LoveRequest({required this.loved});

  /// Love (`true`) or unlove (`false`).
  @JsonKey(name: r'loved', required: true, includeIfNull: false)
  final bool loved;

  @override
  bool operator ==(Object other) =>
      identical(this, other) || other is LoveRequest && other.loved == loved;

  @override
  int get hashCode => loved.hashCode;

  factory LoveRequest.fromJson(Map<String, dynamic> json) =>
      _$LoveRequestFromJson(json);

  Map<String, dynamic> toJson() => _$LoveRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
