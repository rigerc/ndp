//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/song_info.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'smart_preview.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SmartPreview {
  /// Returns a new [SmartPreview] instance.
  SmartPreview({required this.count, required this.songs});

  /// How many songs in the desktop's copy of the library match.
  @JsonKey(name: r'count', required: true, includeIfNull: false)
  final int count;

  /// The first matches (at most 50), in the rules' sort order.
  @JsonKey(name: r'songs', required: true, includeIfNull: false)
  final List<SongInfo> songs;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SmartPreview && other.count == count && other.songs == songs;

  @override
  int get hashCode => count.hashCode + songs.hashCode;

  factory SmartPreview.fromJson(Map<String, dynamic> json) =>
      _$SmartPreviewFromJson(json);

  Map<String, dynamic> toJson() => _$SmartPreviewToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
