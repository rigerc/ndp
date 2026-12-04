//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/queue_source_one_of3.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of1.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of2.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of4.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSource {
  /// Returns a new [QueueSource] instance.
  QueueSource({
    required this.id,

    required this.type,

    required this.ids,

    this.name,
  });

  /// Artist id.
  @JsonKey(name: r'id', required: true, includeIfNull: false)
  final String id;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final QueueSourceTypeEnum type;

  /// Song ids in play order (1 to 5000).
  @JsonKey(name: r'ids', required: true, includeIfNull: false)
  final List<String> ids;

  /// A name for the \"Playing from\" line.
  @JsonKey(name: r'name', required: false, includeIfNull: false)
  final String? name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSource &&
          other.id == id &&
          other.type == type &&
          other.ids == ids &&
          other.name == name;

  @override
  int get hashCode =>
      id.hashCode + type.hashCode + ids.hashCode + name.hashCode;

  factory QueueSource.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceFromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum QueueSourceTypeEnum {
  @JsonValue(r'album')
  album(r'album'),
  @JsonValue(r'playlist')
  playlist(r'playlist'),
  @JsonValue(r'smartPlaylist')
  smartPlaylist(r'smartPlaylist'),
  @JsonValue(r'artist')
  artist(r'artist'),
  @JsonValue(r'songs')
  songs(r'songs');

  const QueueSourceTypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
