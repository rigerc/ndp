//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/now_playing.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'now_playing_event.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class NowPlayingEvent {
  /// Returns a new [NowPlayingEvent] instance.
  NowPlayingEvent({required this.data, required this.seq, required this.type});

  /// The payload.
  @JsonKey(name: r'data', required: true, includeIfNull: false)
  final NowPlaying data;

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
      other is NowPlayingEvent &&
          other.data == data &&
          other.seq == seq &&
          other.type == type;

  @override
  int get hashCode => data.hashCode + seq.hashCode + type.hashCode;

  factory NowPlayingEvent.fromJson(Map<String, dynamic> json) =>
      _$NowPlayingEventFromJson(json);

  Map<String, dynamic> toJson() => _$NowPlayingEventToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
