// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'smart_preview.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SmartPreviewCWProxy {
  SmartPreview count(int count);

  SmartPreview songs(List<SongInfo> songs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartPreview(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartPreview(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartPreview call({int count, List<SongInfo> songs});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSmartPreview.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSmartPreview.copyWith.fieldName(...)`
class _$SmartPreviewCWProxyImpl implements _$SmartPreviewCWProxy {
  const _$SmartPreviewCWProxyImpl(this._value);

  final SmartPreview _value;

  @override
  SmartPreview count(int count) => this(count: count);

  @override
  SmartPreview songs(List<SongInfo> songs) => this(songs: songs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartPreview(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartPreview(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartPreview call({
    Object? count = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
  }) {
    return SmartPreview(
      count: count == const $CopyWithPlaceholder()
          ? _value.count
          // ignore: cast_nullable_to_non_nullable
          : count as int,
      songs: songs == const $CopyWithPlaceholder()
          ? _value.songs
          // ignore: cast_nullable_to_non_nullable
          : songs as List<SongInfo>,
    );
  }
}

extension $SmartPreviewCopyWith on SmartPreview {
  /// Returns a callable class that can be used as follows: `instanceOfSmartPreview.copyWith(...)` or like so:`instanceOfSmartPreview.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SmartPreviewCWProxy get copyWith => _$SmartPreviewCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SmartPreview _$SmartPreviewFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SmartPreview', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['count', 'songs']);
      final val = SmartPreview(
        count: $checkedConvert('count', (v) => (v as num).toInt()),
        songs: $checkedConvert(
          'songs',
          (v) => (v as List<dynamic>)
              .map((e) => SongInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$SmartPreviewToJson(SmartPreview instance) =>
    <String, dynamic>{
      'count': instance.count,
      'songs': instance.songs.map((e) => e.toJson()).toList(),
    };
