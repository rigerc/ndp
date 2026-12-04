//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'select_output_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SelectOutputRequest {
  /// Returns a new [SelectOutputRequest] instance.
  SelectOutputRequest({this.device});

  /// An id from `GET /outputs`; `null` selects the system default.
  @JsonKey(name: r'device', required: false, includeIfNull: false)
  final String? device;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SelectOutputRequest && other.device == device;

  @override
  int get hashCode => (device == null ? 0 : device.hashCode);

  factory SelectOutputRequest.fromJson(Map<String, dynamic> json) =>
      _$SelectOutputRequestFromJson(json);

  Map<String, dynamic> toJson() => _$SelectOutputRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
