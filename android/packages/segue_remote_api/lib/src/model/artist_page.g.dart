// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'artist_page.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ArtistPageCWProxy {
  ArtistPage items(List<ArtistInfo> items);

  ArtistPage limit(int limit);

  ArtistPage offset(int offset);

  ArtistPage total(int total);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ArtistPage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ArtistPage(...).copyWith(id: 12, name: "My name")
  /// ````
  ArtistPage call({List<ArtistInfo> items, int limit, int offset, int total});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfArtistPage.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfArtistPage.copyWith.fieldName(...)`
class _$ArtistPageCWProxyImpl implements _$ArtistPageCWProxy {
  const _$ArtistPageCWProxyImpl(this._value);

  final ArtistPage _value;

  @override
  ArtistPage items(List<ArtistInfo> items) => this(items: items);

  @override
  ArtistPage limit(int limit) => this(limit: limit);

  @override
  ArtistPage offset(int offset) => this(offset: offset);

  @override
  ArtistPage total(int total) => this(total: total);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ArtistPage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ArtistPage(...).copyWith(id: 12, name: "My name")
  /// ````
  ArtistPage call({
    Object? items = const $CopyWithPlaceholder(),
    Object? limit = const $CopyWithPlaceholder(),
    Object? offset = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
  }) {
    return ArtistPage(
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<ArtistInfo>,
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

extension $ArtistPageCopyWith on ArtistPage {
  /// Returns a callable class that can be used as follows: `instanceOfArtistPage.copyWith(...)` or like so:`instanceOfArtistPage.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ArtistPageCWProxy get copyWith => _$ArtistPageCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ArtistPage _$ArtistPageFromJson(Map<String, dynamic> json) => $checkedCreate(
  'ArtistPage',
  json,
  ($checkedConvert) {
    $checkKeys(json, requiredKeys: const ['items', 'limit', 'offset', 'total']);
    final val = ArtistPage(
      items: $checkedConvert(
        'items',
        (v) => (v as List<dynamic>)
            .map((e) => ArtistInfo.fromJson(e as Map<String, dynamic>))
            .toList(),
      ),
      limit: $checkedConvert('limit', (v) => (v as num).toInt()),
      offset: $checkedConvert('offset', (v) => (v as num).toInt()),
      total: $checkedConvert('total', (v) => (v as num).toInt()),
    );
    return val;
  },
);

Map<String, dynamic> _$ArtistPageToJson(ArtistPage instance) =>
    <String, dynamic>{
      'items': instance.items.map((e) => e.toJson()).toList(),
      'limit': instance.limit,
      'offset': instance.offset,
      'total': instance.total,
    };
