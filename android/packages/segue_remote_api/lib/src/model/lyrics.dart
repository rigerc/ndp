//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/lyric_line.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'lyrics.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class Lyrics {
  /// Returns a new [Lyrics] instance.
  Lyrics({required this.lines, required this.synced});

  /// The lines in order.
  @JsonKey(name: r'lines', required: true, includeIfNull: false)
  final List<LyricLine> lines;

  /// True when every line has a start time.
  @JsonKey(name: r'synced', required: true, includeIfNull: false)
  final bool synced;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Lyrics && other.lines == lines && other.synced == synced;

  @override
  int get hashCode => lines.hashCode + synced.hashCode;

  factory Lyrics.fromJson(Map<String, dynamic> json) => _$LyricsFromJson(json);

  Map<String, dynamic> toJson() => _$LyricsToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
