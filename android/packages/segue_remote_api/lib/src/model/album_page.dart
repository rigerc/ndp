//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/album_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'album_page.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class AlbumPage {
  /// Returns a new [AlbumPage] instance.
  AlbumPage({
    required this.items,

    required this.limit,

    required this.offset,

    required this.total,
  });

  /// The albums of this page.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<AlbumInfo> items;

  /// The limit used.
  // minimum: 0
  @JsonKey(name: r'limit', required: true, includeIfNull: false)
  final int limit;

  /// Offset of this page.
  // minimum: 0
  @JsonKey(name: r'offset', required: true, includeIfNull: false)
  final int offset;

  /// How many albums match in total.
  // minimum: 0
  @JsonKey(name: r'total', required: true, includeIfNull: false)
  final int total;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AlbumPage &&
          other.items == items &&
          other.limit == limit &&
          other.offset == offset &&
          other.total == total;

  @override
  int get hashCode =>
      items.hashCode + limit.hashCode + offset.hashCode + total.hashCode;

  factory AlbumPage.fromJson(Map<String, dynamic> json) =>
      _$AlbumPageFromJson(json);

  Map<String, dynamic> toJson() => _$AlbumPageToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
