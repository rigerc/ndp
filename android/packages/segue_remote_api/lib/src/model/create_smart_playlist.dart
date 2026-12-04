//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'create_smart_playlist.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class CreateSmartPlaylist {
  /// Returns a new [CreateSmartPlaylist] instance.
  CreateSmartPlaylist({
    this.comment,

    required this.criteria,

    required this.name,

    required this.public,
  });

  /// A description.
  @JsonKey(name: r'comment', required: false, includeIfNull: false)
  final String? comment;

  /// The rules; see [`SmartPreviewRequest::criteria`].
  @JsonKey(name: r'criteria', required: true, includeIfNull: false)
  final Object criteria;

  /// The name (not empty).
  @JsonKey(name: r'name', required: true, includeIfNull: false)
  final String name;

  /// Whether other users of the server can see it.
  @JsonKey(name: r'public', required: true, includeIfNull: false)
  final bool public;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is CreateSmartPlaylist &&
          other.comment == comment &&
          other.criteria == criteria &&
          other.name == name &&
          other.public == public;

  @override
  int get hashCode =>
      (comment == null ? 0 : comment.hashCode) +
      criteria.hashCode +
      name.hashCode +
      public.hashCode;

  factory CreateSmartPlaylist.fromJson(Map<String, dynamic> json) =>
      _$CreateSmartPlaylistFromJson(json);

  Map<String, dynamic> toJson() => _$CreateSmartPlaylistToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
