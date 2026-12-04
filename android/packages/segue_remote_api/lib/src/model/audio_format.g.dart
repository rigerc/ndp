// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'audio_format.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$AudioFormatCWProxy {
  AudioFormat bitDepth(int? bitDepth);

  AudioFormat channels(int channels);

  AudioFormat codec(String codec);

  AudioFormat sampleRate(int sampleRate);

  AudioFormat transcoded(bool transcoded);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AudioFormat(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AudioFormat(...).copyWith(id: 12, name: "My name")
  /// ````
  AudioFormat call({
    int? bitDepth,
    int channels,
    String codec,
    int sampleRate,
    bool transcoded,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfAudioFormat.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfAudioFormat.copyWith.fieldName(...)`
class _$AudioFormatCWProxyImpl implements _$AudioFormatCWProxy {
  const _$AudioFormatCWProxyImpl(this._value);

  final AudioFormat _value;

  @override
  AudioFormat bitDepth(int? bitDepth) => this(bitDepth: bitDepth);

  @override
  AudioFormat channels(int channels) => this(channels: channels);

  @override
  AudioFormat codec(String codec) => this(codec: codec);

  @override
  AudioFormat sampleRate(int sampleRate) => this(sampleRate: sampleRate);

  @override
  AudioFormat transcoded(bool transcoded) => this(transcoded: transcoded);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AudioFormat(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AudioFormat(...).copyWith(id: 12, name: "My name")
  /// ````
  AudioFormat call({
    Object? bitDepth = const $CopyWithPlaceholder(),
    Object? channels = const $CopyWithPlaceholder(),
    Object? codec = const $CopyWithPlaceholder(),
    Object? sampleRate = const $CopyWithPlaceholder(),
    Object? transcoded = const $CopyWithPlaceholder(),
  }) {
    return AudioFormat(
      bitDepth: bitDepth == const $CopyWithPlaceholder()
          ? _value.bitDepth
          // ignore: cast_nullable_to_non_nullable
          : bitDepth as int?,
      channels: channels == const $CopyWithPlaceholder()
          ? _value.channels
          // ignore: cast_nullable_to_non_nullable
          : channels as int,
      codec: codec == const $CopyWithPlaceholder()
          ? _value.codec
          // ignore: cast_nullable_to_non_nullable
          : codec as String,
      sampleRate: sampleRate == const $CopyWithPlaceholder()
          ? _value.sampleRate
          // ignore: cast_nullable_to_non_nullable
          : sampleRate as int,
      transcoded: transcoded == const $CopyWithPlaceholder()
          ? _value.transcoded
          // ignore: cast_nullable_to_non_nullable
          : transcoded as bool,
    );
  }
}

extension $AudioFormatCopyWith on AudioFormat {
  /// Returns a callable class that can be used as follows: `instanceOfAudioFormat.copyWith(...)` or like so:`instanceOfAudioFormat.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$AudioFormatCWProxy get copyWith => _$AudioFormatCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AudioFormat _$AudioFormatFromJson(Map<String, dynamic> json) =>
    $checkedCreate('AudioFormat', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['channels', 'codec', 'sampleRate', 'transcoded'],
      );
      final val = AudioFormat(
        bitDepth: $checkedConvert('bitDepth', (v) => (v as num?)?.toInt()),
        channels: $checkedConvert('channels', (v) => (v as num).toInt()),
        codec: $checkedConvert('codec', (v) => v as String),
        sampleRate: $checkedConvert('sampleRate', (v) => (v as num).toInt()),
        transcoded: $checkedConvert('transcoded', (v) => v as bool),
      );
      return val;
    });

Map<String, dynamic> _$AudioFormatToJson(AudioFormat instance) =>
    <String, dynamic>{
      'bitDepth': ?instance.bitDepth,
      'channels': instance.channels,
      'codec': instance.codec,
      'sampleRate': instance.sampleRate,
      'transcoded': instance.transcoded,
    };
