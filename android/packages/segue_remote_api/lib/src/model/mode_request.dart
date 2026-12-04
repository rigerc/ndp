//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/repeat_mode.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'mode_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ModeRequest {
  /// Returns a new [ModeRequest] instance.
  ModeRequest({this.repeat, this.shuffle});

  /// Set the repeat mode.
  @JsonKey(name: r'repeat', required: false, includeIfNull: false)
  final RepeatMode? repeat;

  /// Turn shuffle on or off.
  @JsonKey(name: r'shuffle', required: false, includeIfNull: false)
  final bool? shuffle;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ModeRequest &&
          other.repeat == repeat &&
          other.shuffle == shuffle;

  @override
  int get hashCode =>
      (repeat == null ? 0 : repeat.hashCode) +
      (shuffle == null ? 0 : shuffle.hashCode);

  factory ModeRequest.fromJson(Map<String, dynamic> json) =>
      _$ModeRequestFromJson(json);

  Map<String, dynamic> toJson() => _$ModeRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
