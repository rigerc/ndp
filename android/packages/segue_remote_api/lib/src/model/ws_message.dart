//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/library_event.dart';
import 'package:segue_remote_api/src/model/now_playing_event.dart';
import 'package:segue_remote_api/src/model/library_message.dart';
import 'package:segue_remote_api/src/model/snapshot_message.dart';
import 'package:segue_remote_api/src/model/queue_event.dart';
import 'package:segue_remote_api/src/model/playback_event.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'ws_message.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class WsMessage {
  /// Returns a new [WsMessage] instance.
  WsMessage({required this.data, required this.seq, required this.type});

  /// The payload.
  @JsonKey(name: r'data', required: true, includeIfNull: false)
  final LibraryEvent data;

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
      other is WsMessage &&
          other.data == data &&
          other.seq == seq &&
          other.type == type;

  @override
  int get hashCode => data.hashCode + seq.hashCode + type.hashCode;

  factory WsMessage.fromJson(Map<String, dynamic> json) =>
      _$WsMessageFromJson(json);

  Map<String, dynamic> toJson() => _$WsMessageToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
