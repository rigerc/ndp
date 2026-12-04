//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'jump_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class JumpRequest {
  /// Returns a new [JumpRequest] instance.
  JumpRequest({required this.index});

  /// Index of the entry to play.
  // minimum: 0
  @JsonKey(name: r'index', required: true, includeIfNull: false)
  final int index;

  @override
  bool operator ==(Object other) =>
      identical(this, other) || other is JumpRequest && other.index == index;

  @override
  int get hashCode => index.hashCode;

  factory JumpRequest.fromJson(Map<String, dynamic> json) =>
      _$JumpRequestFromJson(json);

  Map<String, dynamic> toJson() => _$JumpRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
