// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'album_page.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$AlbumPageCWProxy {
  AlbumPage items(List<AlbumInfo> items);

  AlbumPage limit(int limit);

  AlbumPage offset(int offset);

  AlbumPage total(int total);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AlbumPage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AlbumPage(...).copyWith(id: 12, name: "My name")
  /// ````
  AlbumPage call({List<AlbumInfo> items, int limit, int offset, int total});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfAlbumPage.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfAlbumPage.copyWith.fieldName(...)`
class _$AlbumPageCWProxyImpl implements _$AlbumPageCWProxy {
  const _$AlbumPageCWProxyImpl(this._value);

  final AlbumPage _value;

  @override
  AlbumPage items(List<AlbumInfo> items) => this(items: items);

  @override
  AlbumPage limit(int limit) => this(limit: limit);

  @override
  AlbumPage offset(int offset) => this(offset: offset);

  @override
  AlbumPage total(int total) => this(total: total);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AlbumPage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AlbumPage(...).copyWith(id: 12, name: "My name")
  /// ````
  AlbumPage call({
    Object? items = const $CopyWithPlaceholder(),
    Object? limit = const $CopyWithPlaceholder(),
    Object? offset = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
  }) {
    return AlbumPage(
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<AlbumInfo>,
      limit: limit == const $CopyWithPlaceholder()
          ? _value.limit
          // ignore: cast_nullable_to_non_nullable
          : limit as int,
      offset: offset == const $CopyWithPlaceholder()
          ? _value.offset
          // ignore: cast_nullable_to_non_nullable
          : offset as int,
      total: total == const $CopyWithPlaceholder()
          ? _value.total
          // ignore: cast_nullable_to_non_nullable
          : total as int,
    );
  }
}

extension $AlbumPageCopyWith on AlbumPage {
  /// Returns a callable class that can be used as follows: `instanceOfAlbumPage.copyWith(...)` or like so:`instanceOfAlbumPage.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$AlbumPageCWProxy get copyWith => _$AlbumPageCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AlbumPage _$AlbumPageFromJson(Map<String, dynamic> json) => $checkedCreate(
  'AlbumPage',
  json,
  ($checkedConvert) {
    $checkKeys(json, requiredKeys: const ['items', 'limit', 'offset', 'total']);
    final val = AlbumPage(
      items: $checkedConvert(
        'items',
        (v) => (v as List<dynamic>)
            .map((e) => AlbumInfo.fromJson(e as Map<String, dynamic>))
            .toList(),
      ),
      limit: $checkedConvert('limit', (v) => (v as num).toInt()),
      offset: $checkedConvert('offset', (v) => (v as num).toInt()),
      total: $checkedConvert('total', (v) => (v as num).toInt()),
    );
    return val;
  },
);

Map<String, dynamic> _$AlbumPageToJson(AlbumPage instance) => <String, dynamic>{
  'items': instance.items.map((e) => e.toJson()).toList(),
  'limit': instance.limit,
  'offset': instance.offset,
  'total': instance.total,
};
