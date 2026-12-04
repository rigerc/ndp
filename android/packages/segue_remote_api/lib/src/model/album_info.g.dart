// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'album_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$AlbumInfoCWProxy {
  AlbumInfo artist(String? artist);

  AlbumInfo artistId(String? artistId);

  AlbumInfo coverId(String? coverId);

  AlbumInfo durationMs(int durationMs);

  AlbumInfo genre(String? genre);

  AlbumInfo id(String id);

  AlbumInfo loved(bool loved);

  AlbumInfo name(String name);

  AlbumInfo rating(int rating);

  AlbumInfo songCount(int songCount);

  AlbumInfo year(int? year);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AlbumInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AlbumInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  AlbumInfo call({
    String? artist,
    String? artistId,
    String? coverId,
    int durationMs,
    String? genre,
    String id,
    bool loved,
    String name,
    int rating,
    int songCount,
    int? year,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfAlbumInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfAlbumInfo.copyWith.fieldName(...)`
class _$AlbumInfoCWProxyImpl implements _$AlbumInfoCWProxy {
  const _$AlbumInfoCWProxyImpl(this._value);

  final AlbumInfo _value;

  @override
  AlbumInfo artist(String? artist) => this(artist: artist);

  @override
  AlbumInfo artistId(String? artistId) => this(artistId: artistId);

  @override
  AlbumInfo coverId(String? coverId) => this(coverId: coverId);

  @override
  AlbumInfo durationMs(int durationMs) => this(durationMs: durationMs);

  @override
  AlbumInfo genre(String? genre) => this(genre: genre);

  @override
  AlbumInfo id(String id) => this(id: id);

  @override
  AlbumInfo loved(bool loved) => this(loved: loved);

  @override
  AlbumInfo name(String name) => this(name: name);

  @override
  AlbumInfo rating(int rating) => this(rating: rating);

  @override
  AlbumInfo songCount(int songCount) => this(songCount: songCount);

  @override
  AlbumInfo year(int? year) => this(year: year);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AlbumInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AlbumInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  AlbumInfo call({
    Object? artist = const $CopyWithPlaceholder(),
    Object? artistId = const $CopyWithPlaceholder(),
    Object? coverId = const $CopyWithPlaceholder(),
    Object? durationMs = const $CopyWithPlaceholder(),
    Object? genre = const $CopyWithPlaceholder(),
    Object? id = const $CopyWithPlaceholder(),
    Object? loved = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? rating = const $CopyWithPlaceholder(),
    Object? songCount = const $CopyWithPlaceholder(),
    Object? year = const $CopyWithPlaceholder(),
  }) {
    return AlbumInfo(
      artist: artist == const $CopyWithPlaceholder()
          ? _value.artist
          // ignore: cast_nullable_to_non_nullable
          : artist as String?,
      artistId: artistId == const $CopyWithPlaceholder()
          ? _value.artistId
          // ignore: cast_nullable_to_non_nullable
          : artistId as String?,
      coverId: coverId == const $CopyWithPlaceholder()
          ? _value.coverId
          // ignore: cast_nullable_to_non_nullable
          : coverId as String?,
      durationMs: durationMs == const $CopyWithPlaceholder()
          ? _value.durationMs
          // ignore: cast_nullable_to_non_nullable
          : durationMs as int,
      genre: genre == const $CopyWithPlaceholder()
          ? _value.genre
          // ignore: cast_nullable_to_non_nullable
          : genre as String?,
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
      rating: rating == const $CopyWithPlaceholder()
          ? _value.rating
          // ignore: cast_nullable_to_non_nullable
          : rating as int,
      songCount: songCount == const $CopyWithPlaceholder()
          ? _value.songCount
          // ignore: cast_nullable_to_non_nullable
          : songCount as int,
      year: year == const $CopyWithPlaceholder()
          ? _value.year
          // ignore: cast_nullable_to_non_nullable
          : year as int?,
    );
  }
}

extension $AlbumInfoCopyWith on AlbumInfo {
  /// Returns a callable class that can be used as follows: `instanceOfAlbumInfo.copyWith(...)` or like so:`instanceOfAlbumInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$AlbumInfoCWProxy get copyWith => _$AlbumInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AlbumInfo _$AlbumInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('AlbumInfo', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'durationMs',
          'id',
          'loved',
          'name',
          'rating',
          'songCount',
        ],
      );
      final val = AlbumInfo(
        artist: $checkedConvert('artist', (v) => v as String?),
        artistId: $checkedConvert('artistId', (v) => v as String?),
        coverId: $checkedConvert('coverId', (v) => v as String?),
        durationMs: $checkedConvert('durationMs', (v) => (v as num).toInt()),
        genre: $checkedConvert('genre', (v) => v as String?),
        id: $checkedConvert('id', (v) => v as String),
        loved: $checkedConvert('loved', (v) => v as bool),
        name: $checkedConvert('name', (v) => v as String),
        rating: $checkedConvert('rating', (v) => (v as num).toInt()),
        songCount: $checkedConvert('songCount', (v) => (v as num).toInt()),
        year: $checkedConvert('year', (v) => (v as num?)?.toInt()),
      );
      return val;
    });

Map<String, dynamic> _$AlbumInfoToJson(AlbumInfo instance) => <String, dynamic>{
  'artist': ?instance.artist,
  'artistId': ?instance.artistId,
  'coverId': ?instance.coverId,
  'durationMs': instance.durationMs,
  'genre': ?instance.genre,
  'id': instance.id,
  'loved': instance.loved,
  'name': instance.name,
  'rating': instance.rating,
  'songCount': instance.songCount,
  'year': ?instance.year,
};
