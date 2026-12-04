// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'playlist_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PlaylistInfoCWProxy {
  PlaylistInfo durationMs(int durationMs);

  PlaylistInfo id(String id);

  PlaylistInfo name(String name);

  PlaylistInfo owner(String? owner);

  PlaylistInfo public(bool public);

  PlaylistInfo smart(bool smart);

  PlaylistInfo songCount(int songCount);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaylistInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaylistInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaylistInfo call({
    int durationMs,
    String id,
    String name,
    String? owner,
    bool public,
    bool smart,
    int songCount,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPlaylistInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPlaylistInfo.copyWith.fieldName(...)`
class _$PlaylistInfoCWProxyImpl implements _$PlaylistInfoCWProxy {
  const _$PlaylistInfoCWProxyImpl(this._value);

  final PlaylistInfo _value;

  @override
  PlaylistInfo durationMs(int durationMs) => this(durationMs: durationMs);

  @override
  PlaylistInfo id(String id) => this(id: id);

  @override
  PlaylistInfo name(String name) => this(name: name);

  @override
  PlaylistInfo owner(String? owner) => this(owner: owner);

  @override
  PlaylistInfo public(bool public) => this(public: public);

  @override
  PlaylistInfo smart(bool smart) => this(smart: smart);

  @override
  PlaylistInfo songCount(int songCount) => this(songCount: songCount);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaylistInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaylistInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaylistInfo call({
    Object? durationMs = const $CopyWithPlaceholder(),
    Object? id = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? owner = const $CopyWithPlaceholder(),
    Object? public = const $CopyWithPlaceholder(),
    Object? smart = const $CopyWithPlaceholder(),
    Object? songCount = const $CopyWithPlaceholder(),
  }) {
    return PlaylistInfo(
      durationMs: durationMs == const $CopyWithPlaceholder()
          ? _value.durationMs
          // ignore: cast_nullable_to_non_nullable
          : durationMs as int,
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      owner: owner == const $CopyWithPlaceholder()
          ? _value.owner
          // ignore: cast_nullable_to_non_nullable
          : owner as String?,
      public: public == const $CopyWithPlaceholder()
          ? _value.public
          // ignore: cast_nullable_to_non_nullable
          : public as bool,
      smart: smart == const $CopyWithPlaceholder()
          ? _value.smart
          // ignore: cast_nullable_to_non_nullable
          : smart as bool,
      songCount: songCount == const $CopyWithPlaceholder()
          ? _value.songCount
          // ignore: cast_nullable_to_non_nullable
          : songCount as int,
    );
  }
}

extension $PlaylistInfoCopyWith on PlaylistInfo {
  /// Returns a callable class that can be used as follows: `instanceOfPlaylistInfo.copyWith(...)` or like so:`instanceOfPlaylistInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PlaylistInfoCWProxy get copyWith => _$PlaylistInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PlaylistInfo _$PlaylistInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PlaylistInfo', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'durationMs',
          'id',
          'name',
          'public',
          'smart',
          'songCount',
        ],
      );
      final val = PlaylistInfo(
        durationMs: $checkedConvert('durationMs', (v) => (v as num).toInt()),
        id: $checkedConvert('id', (v) => v as String),
        name: $checkedConvert('name', (v) => v as String),
        owner: $checkedConvert('owner', (v) => v as String?),
        public: $checkedConvert('public', (v) => v as bool),
        smart: $checkedConvert('smart', (v) => v as bool),
        songCount: $checkedConvert('songCount', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$PlaylistInfoToJson(PlaylistInfo instance) =>
    <String, dynamic>{
      'durationMs': instance.durationMs,
      'id': instance.id,
      'name': instance.name,
      'owner': ?instance.owner,
      'public': instance.public,
      'smart': instance.smart,
      'songCount': instance.songCount,
    };
