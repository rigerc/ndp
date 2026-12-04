//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/snapshot.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'snapshot_message.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SnapshotMessage {
  /// Returns a new [SnapshotMessage] instance.
  SnapshotMessage({required this.data, required this.seq, required this.type});

  /// The state.
  @JsonKey(name: r'data', required: true, includeIfNull: false)
  final Snapshot data;

  /// Same as `data.seq`.
  // minimum: 0
  @JsonKey(name: r'seq', required: true, includeIfNull: false)
  final int seq;

  /// Always the string `snapshot`.
  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final String type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SnapshotMessage &&
          other.data == data &&
          other.seq == seq &&
          other.type == type;

  @override
  int get hashCode => data.hashCode + seq.hashCode + type.hashCode;

  factory SnapshotMessage.fromJson(Map<String, dynamic> json) =>
      _$SnapshotMessageFromJson(json);

  Map<String, dynamic> toJson() => _$SnapshotMessageToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
