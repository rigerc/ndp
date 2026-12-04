// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventCWProxy {
  LibraryEvent mode(String mode);

  LibraryEvent type(LibraryEventTypeEnum type);

  LibraryEvent done(int done);

  LibraryEvent phase(String phase);

  LibraryEvent total(int? total);

  LibraryEvent albums(int albums);

  LibraryEvent error(String? error);

  LibraryEvent ok(bool ok);

  LibraryEvent pruned(int pruned);

  LibraryEvent songs(int songs);

  LibraryEvent id(String id);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEvent call({
    String mode,
    LibraryEventTypeEnum type,
    int done,
    String phase,
    int? total,
    int albums,
    String? error,
    bool ok,
    int pruned,
    int songs,
    String id,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEvent.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEvent.copyWith.fieldName(...)`
class _$LibraryEventCWProxyImpl implements _$LibraryEventCWProxy {
  const _$LibraryEventCWProxyImpl(this._value);

  final LibraryEvent _value;

  @override
  LibraryEvent mode(String mode) => this(mode: mode);

  @override
  LibraryEvent type(LibraryEventTypeEnum type) => this(type: type);

  @override
  LibraryEvent done(int done) => this(done: done);

  @override
  LibraryEvent phase(String phase) => this(phase: phase);

  @override
  LibraryEvent total(int? total) => this(total: total);

  @override
  LibraryEvent albums(int albums) => this(albums: albums);

  @override
  LibraryEvent error(String? error) => this(error: error);

  @override
  LibraryEvent ok(bool ok) => this(ok: ok);

  @override
  LibraryEvent pruned(int pruned) => this(pruned: pruned);

  @override
  LibraryEvent songs(int songs) => this(songs: songs);

  @override
  LibraryEvent id(String id) => this(id: id);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEvent call({
    Object? mode = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
    Object? done = const $CopyWithPlaceholder(),
    Object? phase = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
    Object? albums = const $CopyWithPlaceholder(),
    Object? error = const $CopyWithPlaceholder(),
    Object? ok = const $CopyWithPlaceholder(),
    Object? pruned = const $CopyWithPlaceholder(),
    Object? songs = const $CopyWithPlaceholder(),
    Object? id = const $CopyWithPlaceholder(),
  }) {
    return LibraryEvent(
      mode: mode == const $CopyWithPlaceholder()
          ? _value.mode
          // ignore: cast_nullable_to_non_nullable
          : mode as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventTypeEnum,
      done: done == const $CopyWithPlaceholder()
          ? _value.done
          // ignore: cast_nullable_to_non_nullable
          : done as int,
      phase: phase == const $CopyWithPlaceholder()
          ? _value.phase
          // ignore: cast_nullable_to_non_nullable
          : phase as String,
      total: total == const $CopyWithPlaceholder()
          ? _value.total
          // ignore: cast_nullable_to_non_nullable
          : total as int?,
      albums: albums == const $CopyWithPlaceholder()
          ? _value.albums
          // ignore: cast_nullable_to_non_nullable
          : albums as int,
      error: error == const $CopyWithPlaceholder()
          ? _value.error
          // ignore: cast_nullable_to_non_nullable
          : error as String?,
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
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
    );
  }
}

extension $LibraryEventCopyWith on LibraryEvent {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEvent.copyWith(...)` or like so:`instanceOfLibraryEvent.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventCWProxy get copyWith => _$LibraryEventCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEvent _$LibraryEventFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEvent', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'mode',
          'type',
          'done',
          'phase',
          'albums',
          'ok',
          'pruned',
          'songs',
          'id',
        ],
      );
      final val = LibraryEvent(
        mode: $checkedConvert('mode', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventTypeEnumEnumMap, v),
        ),
        done: $checkedConvert('done', (v) => (v as num).toInt()),
        phase: $checkedConvert('phase', (v) => v as String),
        total: $checkedConvert('total', (v) => (v as num?)?.toInt()),
        albums: $checkedConvert('albums', (v) => (v as num).toInt()),
        error: $checkedConvert('error', (v) => v as String?),
        ok: $checkedConvert('ok', (v) => v as bool),
        pruned: $checkedConvert('pruned', (v) => (v as num).toInt()),
        songs: $checkedConvert('songs', (v) => (v as num).toInt()),
        id: $checkedConvert('id', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventToJson(LibraryEvent instance) =>
    <String, dynamic>{
      'mode': instance.mode,
      'type': _$LibraryEventTypeEnumEnumMap[instance.type]!,
      'done': instance.done,
      'phase': instance.phase,
      'total': ?instance.total,
      'albums': instance.albums,
      'error': ?instance.error,
      'ok': instance.ok,
      'pruned': instance.pruned,
      'songs': instance.songs,
      'id': instance.id,
    };

const _$LibraryEventTypeEnumEnumMap = {
  LibraryEventTypeEnum.syncStarted: 'syncStarted',
  LibraryEventTypeEnum.syncProgress: 'syncProgress',
  LibraryEventTypeEnum.syncFinished: 'syncFinished',
  LibraryEventTypeEnum.playlistsChanged: 'playlistsChanged',
  LibraryEventTypeEnum.songChanged: 'songChanged',
  LibraryEventTypeEnum.filterChanged: 'filterChanged',
};
