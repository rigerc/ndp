//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'features.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class Features {
  /// Returns a new [Features] instance.
  Features({
    required this.artwork,

    required this.events,

    required this.lyrics,

    required this.outputs,

    required this.smartPlaylistEditing,

    required this.smartPlaylistsReadOnly,
  });

  /// `GET /artwork/{id}` is served.
  @JsonKey(name: r'artwork', required: true, includeIfNull: false)
  final bool artwork;

  /// The events WebSocket is served.
  @JsonKey(name: r'events', required: true, includeIfNull: false)
  final bool events;

  /// `GET /songs/{id}/lyrics` is served.
  @JsonKey(name: r'lyrics', required: true, includeIfNull: false)
  final bool lyrics;

  /// `GET /outputs` and `PUT /outputs/current` are served.
  @JsonKey(name: r'outputs', required: true, includeIfNull: false)
  final bool outputs;

  /// Smart playlists can be created, changed and deleted (`/smart/fields`, `/smart/preview`, `POST /playlists`, `PUT` and `DELETE /playlists/{id}`). Saving still needs the desktop's server to allow it; see problem type `nativeApiUnavailable`.
  @JsonKey(name: r'smartPlaylistEditing', required: true, includeIfNull: false)
  final bool smartPlaylistEditing;

  /// `GET /playlists/{id}` returns the rules of smart playlists.
  @JsonKey(
    name: r'smartPlaylistsReadOnly',
    required: true,
    includeIfNull: false,
  )
  final bool smartPlaylistsReadOnly;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Features &&
          other.artwork == artwork &&
          other.events == events &&
          other.lyrics == lyrics &&
          other.outputs == outputs &&
          other.smartPlaylistEditing == smartPlaylistEditing &&
          other.smartPlaylistsReadOnly == smartPlaylistsReadOnly;

  @override
  int get hashCode =>
      artwork.hashCode +
      events.hashCode +
      lyrics.hashCode +
      outputs.hashCode +
      smartPlaylistEditing.hashCode +
      smartPlaylistsReadOnly.hashCode;

  factory Features.fromJson(Map<String, dynamic> json) =>
      _$FeaturesFromJson(json);

  Map<String, dynamic> toJson() => _$FeaturesToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
