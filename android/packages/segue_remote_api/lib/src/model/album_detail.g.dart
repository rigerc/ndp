// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'album_detail.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$AlbumDetailCWProxy {
  AlbumDetail album(AlbumInfo album);

  AlbumDetail songs(List<SongInfo> songs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AlbumDetail(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AlbumDetail(...).copyWith(id: 12, name: "My name")
  /// ````
  AlbumDetail call({AlbumInfo album, List<SongInfo> songs});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfAlbumDetail.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfAlbumDetail.copyWith.fieldName(...)`
class _$AlbumDetailCWProxyImpl implements _$AlbumDetailCWProxy {
  const _$AlbumDetailCWProxyImpl(this._value);

  final AlbumDetail _value;

  @override
  AlbumDetail album(AlbumInfo album) => this(album: album);

  @override
  AlbumDetail songs(List<SongInfo> songs) => this(songs: songs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AlbumDetail(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AlbumDetail(...).copyWith(id: 12, name: "My name")
  /// ````
  AlbumDetail call({
    Object? album = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
  }) {
    return AlbumDetail(
      album: album == const $CopyWithPlaceholder()
          ? _value.album
          // ignore: cast_nullable_to_non_nullable
          : album as AlbumInfo,
      songs: songs == const $CopyWithPlaceholder()
          ? _value.songs
          // ignore: cast_nullable_to_non_nullable
          : songs as List<SongInfo>,
    );
  }
}

extension $AlbumDetailCopyWith on AlbumDetail {
  /// Returns a callable class that can be used as follows: `instanceOfAlbumDetail.copyWith(...)` or like so:`instanceOfAlbumDetail.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$AlbumDetailCWProxy get copyWith => _$AlbumDetailCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AlbumDetail _$AlbumDetailFromJson(Map<String, dynamic> json) =>
    $checkedCreate('AlbumDetail', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['album', 'songs']);
      final val = AlbumDetail(
        album: $checkedConvert(
          'album',
          (v) => AlbumInfo.fromJson(v as Map<String, dynamic>),
        ),
        songs: $checkedConvert(
          'songs',
          (v) => (v as List<dynamic>)
              .map((e) => SongInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$AlbumDetailToJson(AlbumDetail instance) =>
    <String, dynamic>{
      'album': instance.album.toJson(),
      'songs': instance.songs.map((e) => e.toJson()).toList(),
    };
