//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'seek_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SeekRequest {
  /// Returns a new [SeekRequest] instance.
  SeekRequest({required this.positionMs});

  /// Target position in milliseconds.
  // minimum: 0
  @JsonKey(name: r'positionMs', required: true, includeIfNull: false)
  final int positionMs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SeekRequest && other.positionMs == positionMs;

  @override
  int get hashCode => positionMs.hashCode;

  factory SeekRequest.fromJson(Map<String, dynamic> json) =>
      _$SeekRequestFromJson(json);

  Map<String, dynamic> toJson() => _$SeekRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
