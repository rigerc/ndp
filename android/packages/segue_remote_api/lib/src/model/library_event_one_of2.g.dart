// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event_one_of2.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventOneOf2CWProxy {
  LibraryEventOneOf2 albums(int albums);

  LibraryEventOneOf2 error(String? error);

  LibraryEventOneOf2 mode(String mode);

  LibraryEventOneOf2 ok(bool ok);

  LibraryEventOneOf2 pruned(int pruned);

  LibraryEventOneOf2 songs(int songs);

  LibraryEventOneOf2 type(LibraryEventOneOf2TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf2(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf2(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf2 call({
    int albums,
    String? error,
    String mode,
    bool ok,
    int pruned,
    int songs,
    LibraryEventOneOf2TypeEnum type,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEventOneOf2.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEventOneOf2.copyWith.fieldName(...)`
class _$LibraryEventOneOf2CWProxyImpl implements _$LibraryEventOneOf2CWProxy {
  const _$LibraryEventOneOf2CWProxyImpl(this._value);

  final LibraryEventOneOf2 _value;

  @override
  LibraryEventOneOf2 albums(int albums) => this(albums: albums);

  @override
  LibraryEventOneOf2 error(String? error) => this(error: error);

  @override
  LibraryEventOneOf2 mode(String mode) => this(mode: mode);

  @override
  LibraryEventOneOf2 ok(bool ok) => this(ok: ok);

  @override
  LibraryEventOneOf2 pruned(int pruned) => this(pruned: pruned);

  @override
  LibraryEventOneOf2 songs(int songs) => this(songs: songs);

  @override
  LibraryEventOneOf2 type(LibraryEventOneOf2TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf2(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf2(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf2 call({
    Object? albums = const $CopyWithPlaceholder(),
    Object? error = const $CopyWithPlaceholder(),
    Object? mode = const $CopyWithPlaceholder(),
    Object? ok = const $CopyWithPlaceholder(),
    Object? pruned = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return LibraryEventOneOf2(
      albums: albums == const $CopyWithPlaceholder()
          ? _value.albums
          // ignore: cast_nullable_to_non_nullable
          : albums as int,
      error: error == const $CopyWithPlaceholder()
          ? _value.error
          // ignore: cast_nullable_to_non_nullable
          : error as String?,
      mode: mode == const $CopyWithPlaceholder()
          ? _value.mode
          // ignore: cast_nullable_to_non_nullable
          : mode as String,
      ok: ok == const $CopyWithPlaceholder()
          ? _value.ok
          // ignore: cast_nullable_to_non_nullable
          : ok as bool,
      pruned: pruned == const $CopyWithPlaceholder()
          ? _value.pruned
          // ignore: cast_nullable_to_non_nullable
          : pruned as int,
      songs: songs == const $CopyWithPlaceholder()
          ? _value.songs
          // ignore: cast_nullable_to_non_nullable
          : songs as int,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventOneOf2TypeEnum,
    );
  }
}

extension $LibraryEventOneOf2CopyWith on LibraryEventOneOf2 {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEventOneOf2.copyWith(...)` or like so:`instanceOfLibraryEventOneOf2.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventOneOf2CWProxy get copyWith =>
      _$LibraryEventOneOf2CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEventOneOf2 _$LibraryEventOneOf2FromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEventOneOf2', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['albums', 'mode', 'ok', 'pruned', 'songs', 'type'],
      );
      final val = LibraryEventOneOf2(
        albums: $checkedConvert('albums', (v) => (v as num).toInt()),
        error: $checkedConvert('error', (v) => v as String?),
        mode: $checkedConvert('mode', (v) => v as String),
        ok: $checkedConvert('ok', (v) => v as bool),
        pruned: $checkedConvert('pruned', (v) => (v as num).toInt()),
        songs: $checkedConvert('songs', (v) => (v as num).toInt()),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventOneOf2TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventOneOf2ToJson(LibraryEventOneOf2 instance) =>
    <String, dynamic>{
      'albums': instance.albums,
      'error': ?instance.error,
      'mode': instance.mode,
      'ok': instance.ok,
      'pruned': instance.pruned,
      'songs': instance.songs,
      'type': _$LibraryEventOneOf2TypeEnumEnumMap[instance.type]!,
    };

const _$LibraryEventOneOf2TypeEnumEnumMap = {
  LibraryEventOneOf2TypeEnum.syncFinished: 'syncFinished',
};
