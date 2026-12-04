//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'volume_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class VolumeRequest {
  /// Returns a new [VolumeRequest] instance.
  VolumeRequest({required this.volume});

  /// 0 to 100.
  // minimum: 0
  // maximum: 100
  @JsonKey(name: r'volume', required: true, includeIfNull: false)
  final int volume;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is VolumeRequest && other.volume == volume;

  @override
  int get hashCode => volume.hashCode;

  factory VolumeRequest.fromJson(Map<String, dynamic> json) =>
      _$VolumeRequestFromJson(json);

  Map<String, dynamic> toJson() => _$VolumeRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
