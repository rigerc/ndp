//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'audio_format.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class AudioFormat {
  /// Returns a new [AudioFormat] instance.
  AudioFormat({
    this.bitDepth,

    required this.channels,

    required this.codec,

    required this.sampleRate,

    required this.transcoded,
  });

  /// Bit depth, when the codec has one.
  // minimum: 0
  @JsonKey(name: r'bitDepth', required: false, includeIfNull: false)
  final int? bitDepth;

  /// Channel count.
  // minimum: 0
  @JsonKey(name: r'channels', required: true, includeIfNull: false)
  final int channels;

  /// Codec name such as `flac`.
  @JsonKey(name: r'codec', required: true, includeIfNull: false)
  final String codec;

  /// Sample rate in Hz.
  // minimum: 0
  @JsonKey(name: r'sampleRate', required: true, includeIfNull: false)
  final int sampleRate;

  /// Whether the server transcoded it.
  @JsonKey(name: r'transcoded', required: true, includeIfNull: false)
  final bool transcoded;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is AudioFormat &&
          other.bitDepth == bitDepth &&
          other.channels == channels &&
          other.codec == codec &&
          other.sampleRate == sampleRate &&
          other.transcoded == transcoded;

  @override
  int get hashCode =>
      (bitDepth == null ? 0 : bitDepth.hashCode) +
      channels.hashCode +
      codec.hashCode +
      sampleRate.hashCode +
      transcoded.hashCode;

  factory AudioFormat.fromJson(Map<String, dynamic> json) =>
      _$AudioFormatFromJson(json);

  Map<String, dynamic> toJson() => _$AudioFormatToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
