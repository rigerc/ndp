//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_patch.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_change.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueChange {
  /// Returns a new [QueueChange] instance.
  QueueChange({required this.patch_, required this.version});

  /// The change.
  @JsonKey(name: r'patch', required: true, includeIfNull: false)
  final QueuePatch patch_;

  /// The queue version after `patch`.
  // minimum: 0
  @JsonKey(name: r'version', required: true, includeIfNull: false)
  final int version;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueChange &&
          other.patch_ == patch_ &&
          other.version == version;

  @override
  int get hashCode => patch_.hashCode + version.hashCode;

  factory QueueChange.fromJson(Map<String, dynamic> json) =>
      _$QueueChangeFromJson(json);

  Map<String, dynamic> toJson() => _$QueueChangeToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
