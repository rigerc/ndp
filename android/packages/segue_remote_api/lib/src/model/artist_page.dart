//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/artist_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'artist_page.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ArtistPage {
  /// Returns a new [ArtistPage] instance.
  ArtistPage({
    required this.items,

    required this.limit,

    required this.offset,

    required this.total,
  });

  /// The artists of this page.
  @JsonKey(name: r'items', required: true, includeIfNull: false)
  final List<ArtistInfo> items;

  /// The limit used.
  // minimum: 0
  @JsonKey(name: r'limit', required: true, includeIfNull: false)
  final int limit;

  /// Offset of this page.
  // minimum: 0
  @JsonKey(name: r'offset', required: true, includeIfNull: false)
  final int offset;

  /// How many artists exist in total.
  // minimum: 0
  @JsonKey(name: r'total', required: true, includeIfNull: false)
  final int total;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ArtistPage &&
          other.items == items &&
          other.limit == limit &&
          other.offset == offset &&
          other.total == total;

  @override
  int get hashCode =>
      items.hashCode + limit.hashCode + offset.hashCode + total.hashCode;

  factory ArtistPage.fromJson(Map<String, dynamic> json) =>
      _$ArtistPageFromJson(json);

  Map<String, dynamic> toJson() => _$ArtistPageToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
