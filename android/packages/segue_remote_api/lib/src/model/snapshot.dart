//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/playback_state.dart';
import 'package:segue_remote_api/src/model/queue_state.dart';
import 'package:segue_remote_api/src/model/now_playing.dart';
import 'package:segue_remote_api/src/model/library_state.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'snapshot.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class Snapshot {
  /// Returns a new [Snapshot] instance.
  Snapshot({
    required this.library_,

    required this.nowPlaying,

    required this.playback,

    required this.queue,

    required this.seq,

    required this.serverConnected,
  });

  /// Library state.
  @JsonKey(name: r'library', required: true, includeIfNull: false)
  final LibraryState library_;

  /// The current song.
  @JsonKey(name: r'nowPlaying', required: true, includeIfNull: false)
  final NowPlaying nowPlaying;

  /// Playback.
  @JsonKey(name: r'playback', required: true, includeIfNull: false)
  final PlaybackState playback;

  /// The queue.
  @JsonKey(name: r'queue', required: true, includeIfNull: false)
  final QueueState queue;

  /// The sequence number of the last event this snapshot includes.
  // minimum: 0
  @JsonKey(name: r'seq', required: true, includeIfNull: false)
  final int seq;

  /// Whether the desktop is signed in to its Navidrome server right now.
  @JsonKey(name: r'serverConnected', required: true, includeIfNull: false)
  final bool serverConnected;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Snapshot &&
          other.library_ == library_ &&
          other.nowPlaying == nowPlaying &&
          other.playback == playback &&
          other.queue == queue &&
          other.seq == seq &&
          other.serverConnected == serverConnected;

  @override
  int get hashCode =>
      library_.hashCode +
      nowPlaying.hashCode +
      playback.hashCode +
      queue.hashCode +
      seq.hashCode +
      serverConnected.hashCode;

  factory Snapshot.fromJson(Map<String, dynamic> json) =>
      _$SnapshotFromJson(json);

  Map<String, dynamic> toJson() => _$SnapshotToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
