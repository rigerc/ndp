//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_source.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'replace_queue_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ReplaceQueueRequest {
  /// Returns a new [ReplaceQueueRequest] instance.
  ReplaceQueueRequest({this.play, required this.source_, this.startIndex});

  /// Start playing right away. Default true.
  @JsonKey(name: r'play', required: false, includeIfNull: false)
  final bool? play;

  /// What to queue.
  @JsonKey(name: r'source', required: true, includeIfNull: false)
  final QueueSource source_;

  /// Index of the song to start with. Default 0.
  // minimum: 0
  @JsonKey(name: r'startIndex', required: false, includeIfNull: false)
  final int? startIndex;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ReplaceQueueRequest &&
          other.play == play &&
          other.source_ == source_ &&
          other.startIndex == startIndex;

  @override
  int get hashCode =>
      (play == null ? 0 : play.hashCode) +
      source_.hashCode +
      (startIndex == null ? 0 : startIndex.hashCode);

  factory ReplaceQueueRequest.fromJson(Map<String, dynamic> json) =>
      _$ReplaceQueueRequestFromJson(json);

  Map<String, dynamic> toJson() => _$ReplaceQueueRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
