//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_position.dart';
import 'package:segue_remote_api/src/model/queue_source.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'add_to_queue_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class AddToQueueRequest {
  /// Returns a new [AddToQueueRequest] instance.
  AddToQueueRequest({required this.position, required this.source_});

  /// Where to add it.
  @JsonKey(name: r'position', required: true, includeIfNull: false)
  final QueuePosition position;

  /// What to add.
  @JsonKey(name: r'source', required: true, includeIfNull: false)
  final QueueSource source_;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AddToQueueRequest &&
          other.position == position &&
          other.source_ == source_;

  @override
  int get hashCode => position.hashCode + source_.hashCode;

  factory AddToQueueRequest.fromJson(Map<String, dynamic> json) =>
      _$AddToQueueRequestFromJson(json);

  Map<String, dynamic> toJson() => _$AddToQueueRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
