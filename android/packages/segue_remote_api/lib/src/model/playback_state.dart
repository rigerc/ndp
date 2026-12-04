//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/current_output.dart';
import 'package:segue_remote_api/src/model/position_anchor.dart';
import 'package:segue_remote_api/src/model/play_status.dart';
import 'package:segue_remote_api/src/model/audio_format.dart';
import 'package:segue_remote_api/src/model/repeat_mode.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'playback_state.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PlaybackState {
  /// Returns a new [PlaybackState] instance.
  PlaybackState({
    required this.buffering,

    this.durationMs,

    this.format,

    required this.output,

    required this.position,

    required this.repeat,

    required this.shuffle,

    required this.status,

    required this.volume,
  });

  /// True while a stream is being opened.
  @JsonKey(name: r'buffering', required: true, includeIfNull: false)
  final bool buffering;

  /// Length of the current track in milliseconds, when known.
  // minimum: 0
  @JsonKey(name: r'durationMs', required: false, includeIfNull: false)
  final int? durationMs;

  /// Format of the current track.
  @JsonKey(name: r'format', required: false, includeIfNull: false)
  final AudioFormat? format;

  /// The output device.
  @JsonKey(name: r'output', required: true, includeIfNull: false)
  final CurrentOutput output;

  /// Where in the track we are.
  @JsonKey(name: r'position', required: true, includeIfNull: false)
  final PositionAnchor position;

  /// Repeat mode.
  @JsonKey(name: r'repeat', required: true, includeIfNull: false)
  final RepeatMode repeat;

  /// Shuffle on or off.
  @JsonKey(name: r'shuffle', required: true, includeIfNull: false)
  final bool shuffle;

  /// Playing, paused or stopped.
  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final PlayStatus status;

  /// Volume, 0 to 100.
  // minimum: 0
  @JsonKey(name: r'volume', required: true, includeIfNull: false)
  final int volume;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PlaybackState &&
          other.buffering == buffering &&
          other.durationMs == durationMs &&
          other.format == format &&
          other.output == output &&
          other.position == position &&
          other.repeat == repeat &&
          other.shuffle == shuffle &&
          other.status == status &&
          other.volume == volume;

  @override
  int get hashCode =>
      buffering.hashCode +
      (durationMs == null ? 0 : durationMs.hashCode) +
      (format == null ? 0 : format.hashCode) +
      output.hashCode +
      position.hashCode +
      repeat.hashCode +
      shuffle.hashCode +
      status.hashCode +
      volume.hashCode;

  factory PlaybackState.fromJson(Map<String, dynamic> json) =>
      _$PlaybackStateFromJson(json);

  Map<String, dynamic> toJson() => _$PlaybackStateToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
