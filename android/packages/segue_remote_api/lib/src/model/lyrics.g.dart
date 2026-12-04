// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lyrics.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LyricsCWProxy {
  Lyrics lines(List<LyricLine> lines);

  Lyrics synced(bool synced);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Lyrics(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Lyrics(...).copyWith(id: 12, name: "My name")
  /// ````
  Lyrics call({List<LyricLine> lines, bool synced});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLyrics.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLyrics.copyWith.fieldName(...)`
class _$LyricsCWProxyImpl implements _$LyricsCWProxy {
  const _$LyricsCWProxyImpl(this._value);

  final Lyrics _value;

  @override
  Lyrics lines(List<LyricLine> lines) => this(lines: lines);

  @override
  Lyrics synced(bool synced) => this(synced: synced);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Lyrics(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Lyrics(...).copyWith(id: 12, name: "My name")
  /// ````
  Lyrics call({
    Object? lines = const $CopyWithPlaceholder(),
    Object? synced = const $CopyWithPlaceholder(),
  }) {
    return Lyrics(
      lines: lines == const $CopyWithPlaceholder()
          ? _value.lines
          // ignore: cast_nullable_to_non_nullable
          : lines as List<LyricLine>,
      synced: synced == const $CopyWithPlaceholder()
          ? _value.synced
          // ignore: cast_nullable_to_non_nullable
          : synced as bool,
    );
  }
}

extension $LyricsCopyWith on Lyrics {
  /// Returns a callable class that can be used as follows: `instanceOfLyrics.copyWith(...)` or like so:`instanceOfLyrics.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LyricsCWProxy get copyWith => _$LyricsCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Lyrics _$LyricsFromJson(Map<String, dynamic> json) =>
    $checkedCreate('Lyrics', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['lines', 'synced']);
      final val = Lyrics(
        lines: $checkedConvert(
          'lines',
          (v) => (v as List<dynamic>)
              .map((e) => LyricLine.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        synced: $checkedConvert('synced', (v) => v as bool),
      );
      return val;
    });

Map<String, dynamic> _$LyricsToJson(Lyrics instance) => <String, dynamic>{
  'lines': instance.lines.map((e) => e.toJson()).toList(),
  'synced': instance.synced,
};
