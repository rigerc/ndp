// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'artist_detail.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ArtistDetailCWProxy {
  ArtistDetail albums(List<AlbumInfo> albums);

  ArtistDetail artist(ArtistInfo artist);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ArtistDetail(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ArtistDetail(...).copyWith(id: 12, name: "My name")
  /// ````
  ArtistDetail call({List<AlbumInfo> albums, ArtistInfo artist});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfArtistDetail.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfArtistDetail.copyWith.fieldName(...)`
class _$ArtistDetailCWProxyImpl implements _$ArtistDetailCWProxy {
  const _$ArtistDetailCWProxyImpl(this._value);

  final ArtistDetail _value;

  @override
  ArtistDetail albums(List<AlbumInfo> albums) => this(albums: albums);

  @override
  ArtistDetail artist(ArtistInfo artist) => this(artist: artist);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ArtistDetail(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ArtistDetail(...).copyWith(id: 12, name: "My name")
  /// ````
  ArtistDetail call({
    Object? albums = const $CopyWithPlaceholder(),
    Object? artist = const $CopyWithPlaceholder(),
  }) {
    return ArtistDetail(
      albums: albums == const $CopyWithPlaceholder()
          ? _value.albums
          // ignore: cast_nullable_to_non_nullable
          : albums as List<AlbumInfo>,
      artist: artist == const $CopyWithPlaceholder()
          ? _value.artist
          // ignore: cast_nullable_to_non_nullable
          : artist as ArtistInfo,
    );
  }
}

extension $ArtistDetailCopyWith on ArtistDetail {
  /// Returns a callable class that can be used as follows: `instanceOfArtistDetail.copyWith(...)` or like so:`instanceOfArtistDetail.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ArtistDetailCWProxy get copyWith => _$ArtistDetailCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ArtistDetail _$ArtistDetailFromJson(Map<String, dynamic> json) =>
    $checkedCreate('ArtistDetail', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['albums', 'artist']);
      final val = ArtistDetail(
        albums: $checkedConvert(
          'albums',
          (v) => (v as List<dynamic>)
              .map((e) => AlbumInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        artist: $checkedConvert(
          'artist',
          (v) => ArtistInfo.fromJson(v as Map<String, dynamic>),
        ),
      );
      return val;
    });

Map<String, dynamic> _$ArtistDetailToJson(ArtistDetail instance) =>
    <String, dynamic>{
      'albums': instance.albums.map((e) => e.toJson()).toList(),
      'artist': instance.artist.toJson(),
    };
