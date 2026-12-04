//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/current_output.dart';
import 'package:segue_remote_api/src/model/output_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'outputs_response.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class OutputsResponse {
  /// Returns a new [OutputsResponse] instance.
  OutputsResponse({required this.current, required this.devices});

  /// The selected output.
  @JsonKey(name: r'current', required: true, includeIfNull: false)
  final CurrentOutput current;

  /// The devices the desktop can play on.
  @JsonKey(name: r'devices', required: true, includeIfNull: false)
  final List<OutputInfo> devices;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is OutputsResponse &&
          other.current == current &&
          other.devices == devices;

  @override
  int get hashCode => current.hashCode + devices.hashCode;

  factory OutputsResponse.fromJson(Map<String, dynamic> json) =>
      _$OutputsResponseFromJson(json);

  Map<String, dynamic> toJson() => _$OutputsResponseToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
