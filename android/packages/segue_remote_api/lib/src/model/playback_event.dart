//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/playback_state.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'playback_event.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PlaybackEvent {
  /// Returns a new [PlaybackEvent] instance.
  PlaybackEvent({required this.data, required this.seq, required this.type});

  /// The payload.
  @JsonKey(name: r'data', required: true, includeIfNull: false)
  final PlaybackState data;

  /// Sequence number: rises with every desktop event. The phone sees gaps, because internal events are not forwarded.
  // minimum: 0
  @JsonKey(name: r'seq', required: true, includeIfNull: false)
  final int seq;

  /// The message kind: a fixed string for this message type.
  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final String type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PlaybackEvent &&
          other.data == data &&
          other.seq == seq &&
          other.type == type;

  @override
  int get hashCode => data.hashCode + seq.hashCode + type.hashCode;

  factory PlaybackEvent.fromJson(Map<String, dynamic> json) =>
      _$PlaybackEventFromJson(json);

  Map<String, dynamic> toJson() => _$PlaybackEventToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
