// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'artist_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ArtistInfoCWProxy {
  ArtistInfo albumCount(int albumCount);

  ArtistInfo coverId(String? coverId);

  ArtistInfo id(String id);

  ArtistInfo loved(bool loved);

  ArtistInfo name(String name);

  ArtistInfo songCount(int songCount);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ArtistInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ArtistInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  ArtistInfo call({
    int albumCount,
    String? coverId,
    String id,
    bool loved,
    String name,
    int songCount,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfArtistInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfArtistInfo.copyWith.fieldName(...)`
class _$ArtistInfoCWProxyImpl implements _$ArtistInfoCWProxy {
  const _$ArtistInfoCWProxyImpl(this._value);

  final ArtistInfo _value;

  @override
  ArtistInfo albumCount(int albumCount) => this(albumCount: albumCount);

  @override
  ArtistInfo coverId(String? coverId) => this(coverId: coverId);

  @override
  ArtistInfo id(String id) => this(id: id);

  @override
  ArtistInfo loved(bool loved) => this(loved: loved);

  @override
  ArtistInfo name(String name) => this(name: name);

  @override
  ArtistInfo songCount(int songCount) => this(songCount: songCount);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ArtistInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ArtistInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  ArtistInfo call({
    Object? albumCount = const $CopyWithPlaceholder(),
    Object? coverId = const $CopyWithPlaceholder(),
    Object? id = const $CopyWithPlaceholder(),
    Object? loved = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? songCount = const $CopyWithPlaceholder(),
  }) {
    return ArtistInfo(
      albumCount: albumCount == const $CopyWithPlaceholder()
          ? _value.albumCount
          // ignore: cast_nullable_to_non_nullable
          : albumCount as int,
      coverId: coverId == const $CopyWithPlaceholder()
          ? _value.coverId
          // ignore: cast_nullable_to_non_nullable
          : coverId as String?,
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      loved: loved == const $CopyWithPlaceholder()
          ? _value.loved
          // ignore: cast_nullable_to_non_nullable
          : loved as bool,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      songCount: songCount == const $CopyWithPlaceholder()
          ? _value.songCount
          // ignore: cast_nullable_to_non_nullable
          : songCount as int,
    );
  }
}

extension $ArtistInfoCopyWith on ArtistInfo {
  /// Returns a callable class that can be used as follows: `instanceOfArtistInfo.copyWith(...)` or like so:`instanceOfArtistInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ArtistInfoCWProxy get copyWith => _$ArtistInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ArtistInfo _$ArtistInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('ArtistInfo', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['albumCount', 'id', 'loved', 'name', 'songCount'],
      );
      final val = ArtistInfo(
        albumCount: $checkedConvert('albumCount', (v) => (v as num).toInt()),
        coverId: $checkedConvert('coverId', (v) => v as String?),
        id: $checkedConvert('id', (v) => v as String),
        loved: $checkedConvert('loved', (v) => v as bool),
        name: $checkedConvert('name', (v) => v as String),
        songCount: $checkedConvert('songCount', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$ArtistInfoToJson(ArtistInfo instance) =>
    <String, dynamic>{
      'albumCount': instance.albumCount,
      'coverId': ?instance.coverId,
      'id': instance.id,
      'loved': instance.loved,
      'name': instance.name,
      'songCount': instance.songCount,
    };
