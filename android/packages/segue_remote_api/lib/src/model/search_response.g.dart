// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'search_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SearchResponseCWProxy {
  SearchResponse albums(List<AlbumInfo> albums);

  SearchResponse artists(List<ArtistInfo> artists);

  SearchResponse playlists(List<PlaylistInfo> playlists);

  SearchResponse songs(List<SongInfo> songs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SearchResponse(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SearchResponse(...).copyWith(id: 12, name: "My name")
  /// ````
  SearchResponse call({
    List<AlbumInfo> albums,
    List<ArtistInfo> artists,
    List<PlaylistInfo> playlists,
    List<SongInfo> songs,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSearchResponse.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSearchResponse.copyWith.fieldName(...)`
class _$SearchResponseCWProxyImpl implements _$SearchResponseCWProxy {
  const _$SearchResponseCWProxyImpl(this._value);

  final SearchResponse _value;

  @override
  SearchResponse albums(List<AlbumInfo> albums) => this(albums: albums);

  @override
  SearchResponse artists(List<ArtistInfo> artists) => this(artists: artists);

  @override
  SearchResponse playlists(List<PlaylistInfo> playlists) =>
      this(playlists: playlists);

  @override
  SearchResponse songs(List<SongInfo> songs) => this(songs: songs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SearchResponse(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SearchResponse(...).copyWith(id: 12, name: "My name")
  /// ````
  SearchResponse call({
    Object? albums = const $CopyWithPlaceholder(),
    Object? artists = const $CopyWithPlaceholder(),
    Object? playlists = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
  }) {
    return SearchResponse(
      albums: albums == const $CopyWithPlaceholder()
          ? _value.albums
          // ignore: cast_nullable_to_non_nullable
          : albums as List<AlbumInfo>,
      artists: artists == const $CopyWithPlaceholder()
          ? _value.artists
          // ignore: cast_nullable_to_non_nullable
          : artists as List<ArtistInfo>,
      playlists: playlists == const $CopyWithPlaceholder()
          ? _value.playlists
          // ignore: cast_nullable_to_non_nullable
          : playlists as List<PlaylistInfo>,
      songs: songs == const $CopyWithPlaceholder()
          ? _value.songs
          // ignore: cast_nullable_to_non_nullable
          : songs as List<SongInfo>,
    );
  }
}

extension $SearchResponseCopyWith on SearchResponse {
  /// Returns a callable class that can be used as follows: `instanceOfSearchResponse.copyWith(...)` or like so:`instanceOfSearchResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SearchResponseCWProxy get copyWith => _$SearchResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SearchResponse _$SearchResponseFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SearchResponse', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['albums', 'artists', 'playlists', 'songs'],
      );
      final val = SearchResponse(
        albums: $checkedConvert(
          'albums',
          (v) => (v as List<dynamic>)
              .map((e) => AlbumInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        artists: $checkedConvert(
          'artists',
          (v) => (v as List<dynamic>)
              .map((e) => ArtistInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        playlists: $checkedConvert(
          'playlists',
          (v) => (v as List<dynamic>)
              .map((e) => PlaylistInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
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

Map<String, dynamic> _$SearchResponseToJson(SearchResponse instance) =>
    <String, dynamic>{
      'albums': instance.albums.map((e) => e.toJson()).toList(),
      'artists': instance.artists.map((e) => e.toJson()).toList(),
      'playlists': instance.playlists.map((e) => e.toJson()).toList(),
      'songs': instance.songs.map((e) => e.toJson()).toList(),
    };
