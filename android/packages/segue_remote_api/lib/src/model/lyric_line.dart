//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'lyric_line.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LyricLine {
  /// Returns a new [LyricLine] instance.
  LyricLine({this.startMs, required this.text});

  /// When the line starts, milliseconds; `null` for unsynced lyrics.
  // minimum: 0
  @JsonKey(name: r'startMs', required: false, includeIfNull: false)
  final int? startMs;

  /// The text.
  @JsonKey(name: r'text', required: true, includeIfNull: false)
  final String text;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LyricLine && other.startMs == startMs && other.text == text;

  @override
  int get hashCode => (startMs == null ? 0 : startMs.hashCode) + text.hashCode;

  factory LyricLine.fromJson(Map<String, dynamic> json) =>
      _$LyricLineFromJson(json);

  Map<String, dynamic> toJson() => _$LyricLineToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
