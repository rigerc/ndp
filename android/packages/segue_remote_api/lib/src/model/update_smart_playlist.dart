//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'update_smart_playlist.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class UpdateSmartPlaylist {
  /// Returns a new [UpdateSmartPlaylist] instance.
  UpdateSmartPlaylist({this.comment, this.criteria, this.name, this.public});

  /// A new description.
  @JsonKey(name: r'comment', required: false, includeIfNull: false)
  final String? comment;

  /// New rules.
  @JsonKey(name: r'criteria', required: false, includeIfNull: false)
  final Object? criteria;

  /// A new name (not empty).
  @JsonKey(name: r'name', required: false, includeIfNull: false)
  final String? name;

  /// New visibility.
  @JsonKey(name: r'public', required: false, includeIfNull: false)
  final bool? public;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is UpdateSmartPlaylist &&
          other.comment == comment &&
          other.criteria == criteria &&
          other.name == name &&
          other.public == public;

  @override
  int get hashCode =>
      (comment == null ? 0 : comment.hashCode) +
      (criteria == null ? 0 : criteria.hashCode) +
      (name == null ? 0 : name.hashCode) +
      (public == null ? 0 : public.hashCode);

  factory UpdateSmartPlaylist.fromJson(Map<String, dynamic> json) =>
      _$UpdateSmartPlaylistFromJson(json);

  Map<String, dynamic> toJson() => _$UpdateSmartPlaylistToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
