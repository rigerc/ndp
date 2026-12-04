// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lyric_line.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LyricLineCWProxy {
  LyricLine startMs(int? startMs);

  LyricLine text(String text);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LyricLine(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LyricLine(...).copyWith(id: 12, name: "My name")
  /// ````
  LyricLine call({int? startMs, String text});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLyricLine.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLyricLine.copyWith.fieldName(...)`
class _$LyricLineCWProxyImpl implements _$LyricLineCWProxy {
  const _$LyricLineCWProxyImpl(this._value);

  final LyricLine _value;

  @override
  LyricLine startMs(int? startMs) => this(startMs: startMs);

  @override
  LyricLine text(String text) => this(text: text);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LyricLine(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LyricLine(...).copyWith(id: 12, name: "My name")
  /// ````
  LyricLine call({
    Object? startMs = const $CopyWithPlaceholder(),
    Object? text = const $CopyWithPlaceholder(),
  }) {
    return LyricLine(
      startMs: startMs == const $CopyWithPlaceholder()
          ? _value.startMs
          // ignore: cast_nullable_to_non_nullable
          : startMs as int?,
      text: text == const $CopyWithPlaceholder()
          ? _value.text
          // ignore: cast_nullable_to_non_nullable
          : text as String,
    );
  }
}

extension $LyricLineCopyWith on LyricLine {
  /// Returns a callable class that can be used as follows: `instanceOfLyricLine.copyWith(...)` or like so:`instanceOfLyricLine.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LyricLineCWProxy get copyWith => _$LyricLineCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LyricLine _$LyricLineFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LyricLine', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['text']);
      final val = LyricLine(
        startMs: $checkedConvert('startMs', (v) => (v as num?)?.toInt()),
        text: $checkedConvert('text', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$LyricLineToJson(LyricLine instance) => <String, dynamic>{
  'startMs': ?instance.startMs,
  'text': instance.text,
};
