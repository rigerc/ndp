// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'counts_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$CountsInfoCWProxy {
  CountsInfo albums(int albums);

  CountsInfo artists(int artists);

  CountsInfo playlists(int playlists);

  CountsInfo songs(int songs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CountsInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CountsInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  CountsInfo call({int albums, int artists, int playlists, int songs});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfCountsInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfCountsInfo.copyWith.fieldName(...)`
class _$CountsInfoCWProxyImpl implements _$CountsInfoCWProxy {
  const _$CountsInfoCWProxyImpl(this._value);

  final CountsInfo _value;

  @override
  CountsInfo albums(int albums) => this(albums: albums);

  @override
  CountsInfo artists(int artists) => this(artists: artists);

  @override
  CountsInfo playlists(int playlists) => this(playlists: playlists);

  @override
  CountsInfo songs(int songs) => this(songs: songs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CountsInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CountsInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  CountsInfo call({
    Object? albums = const $CopyWithPlaceholder(),
    Object? artists = const $CopyWithPlaceholder(),
    Object? playlists = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
  }) {
    return CountsInfo(
      albums: albums == const $CopyWithPlaceholder()
          ? _value.albums
          // ignore: cast_nullable_to_non_nullable
          : albums as int,
      artists: artists == const $CopyWithPlaceholder()
          ? _value.artists
          // ignore: cast_nullable_to_non_nullable
          : artists as int,
      playlists: playlists == const $CopyWithPlaceholder()
          ? _value.playlists
          // ignore: cast_nullable_to_non_nullable
          : playlists as int,
      songs: songs == const $CopyWithPlaceholder()
          ? _value.songs
          // ignore: cast_nullable_to_non_nullable
          : songs as int,
    );
  }
}

extension $CountsInfoCopyWith on CountsInfo {
  /// Returns a callable class that can be used as follows: `instanceOfCountsInfo.copyWith(...)` or like so:`instanceOfCountsInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$CountsInfoCWProxy get copyWith => _$CountsInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountsInfo _$CountsInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('CountsInfo', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['albums', 'artists', 'playlists', 'songs'],
      );
      final val = CountsInfo(
        albums: $checkedConvert('albums', (v) => (v as num).toInt()),
        artists: $checkedConvert('artists', (v) => (v as num).toInt()),
        playlists: $checkedConvert('playlists', (v) => (v as num).toInt()),
        songs: $checkedConvert('songs', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$CountsInfoToJson(CountsInfo instance) =>
    <String, dynamic>{
      'albums': instance.albums,
      'artists': instance.artists,
      'playlists': instance.playlists,
      'songs': instance.songs,
    };
