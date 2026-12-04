// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'playlist_detail.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PlaylistDetailCWProxy {
  PlaylistDetail playlist(PlaylistInfo playlist);

  PlaylistDetail rules(Object? rules);

  PlaylistDetail smart(bool smart);

  PlaylistDetail songs(List<SongInfo> songs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaylistDetail(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaylistDetail(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaylistDetail call({
    PlaylistInfo playlist,
    Object? rules,
    bool smart,
    List<SongInfo> songs,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPlaylistDetail.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPlaylistDetail.copyWith.fieldName(...)`
class _$PlaylistDetailCWProxyImpl implements _$PlaylistDetailCWProxy {
  const _$PlaylistDetailCWProxyImpl(this._value);

  final PlaylistDetail _value;

  @override
  PlaylistDetail playlist(PlaylistInfo playlist) => this(playlist: playlist);

  @override
  PlaylistDetail rules(Object? rules) => this(rules: rules);

  @override
  PlaylistDetail smart(bool smart) => this(smart: smart);

  @override
  PlaylistDetail songs(List<SongInfo> songs) => this(songs: songs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaylistDetail(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaylistDetail(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaylistDetail call({
    Object? playlist = const $CopyWithPlaceholder(),
    Object? rules = const $CopyWithPlaceholder(),
    Object? smart = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
  }) {
    return PlaylistDetail(
      playlist: playlist == const $CopyWithPlaceholder()
          ? _value.playlist
          // ignore: cast_nullable_to_non_nullable
          : playlist as PlaylistInfo,
      rules: rules == const $CopyWithPlaceholder()
          ? _value.rules
          // ignore: cast_nullable_to_non_nullable
          : rules as Object?,
      smart: smart == const $CopyWithPlaceholder()
          ? _value.smart
          // ignore: cast_nullable_to_non_nullable
          : smart as bool,
      songs: songs == const $CopyWithPlaceholder()
          ? _value.songs
          // ignore: cast_nullable_to_non_nullable
          : songs as List<SongInfo>,
    );
  }
}

extension $PlaylistDetailCopyWith on PlaylistDetail {
  /// Returns a callable class that can be used as follows: `instanceOfPlaylistDetail.copyWith(...)` or like so:`instanceOfPlaylistDetail.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PlaylistDetailCWProxy get copyWith => _$PlaylistDetailCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PlaylistDetail _$PlaylistDetailFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PlaylistDetail', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['playlist', 'smart', 'songs']);
      final val = PlaylistDetail(
        playlist: $checkedConvert(
          'playlist',
          (v) => PlaylistInfo.fromJson(v as Map<String, dynamic>),
        ),
        rules: $checkedConvert('rules', (v) => v),
        smart: $checkedConvert('smart', (v) => v as bool),
        songs: $checkedConvert(
          'songs',
          (v) => (v as List<dynamic>)
              .map((e) => SongInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$PlaylistDetailToJson(PlaylistDetail instance) =>
    <String, dynamic>{
      'playlist': instance.playlist.toJson(),
      'rules': ?instance.rules,
      'smart': instance.smart,
      'songs': instance.songs.map((e) => e.toJson()).toList(),
    };
