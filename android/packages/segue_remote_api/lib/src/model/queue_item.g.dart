// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_item.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueItemCWProxy {
  QueueItem album(String? album);

  QueueItem artist(String? artist);

  QueueItem coverId(String? coverId);

  QueueItem durationMs(int? durationMs);

  QueueItem songId(String songId);

  QueueItem title(String title);

  QueueItem uid(int uid);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueItem(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueItem(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueItem call({
    String? album,
    String? artist,
    String? coverId,
    int? durationMs,
    String songId,
    String title,
    int uid,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueItem.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueItem.copyWith.fieldName(...)`
class _$QueueItemCWProxyImpl implements _$QueueItemCWProxy {
  const _$QueueItemCWProxyImpl(this._value);

  final QueueItem _value;

  @override
  QueueItem album(String? album) => this(album: album);

  @override
  QueueItem artist(String? artist) => this(artist: artist);

  @override
  QueueItem coverId(String? coverId) => this(coverId: coverId);

  @override
  QueueItem durationMs(int? durationMs) => this(durationMs: durationMs);

  @override
  QueueItem songId(String songId) => this(songId: songId);

  @override
  QueueItem title(String title) => this(title: title);

  @override
  QueueItem uid(int uid) => this(uid: uid);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueItem(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueItem(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueItem call({
    Object? album = const $CopyWithPlaceholder(),
    Object? artist = const $CopyWithPlaceholder(),
    Object? coverId = const $CopyWithPlaceholder(),
    Object? durationMs = const $CopyWithPlaceholder(),
    Object? songId = const $CopyWithPlaceholder(),
    Object? title = const $CopyWithPlaceholder(),
    Object? uid = const $CopyWithPlaceholder(),
  }) {
    return QueueItem(
      album: album == const $CopyWithPlaceholder()
          ? _value.album
          // ignore: cast_nullable_to_non_nullable
          : album as String?,
      artist: artist == const $CopyWithPlaceholder()
          ? _value.artist
          // ignore: cast_nullable_to_non_nullable
          : artist as String?,
      coverId: coverId == const $CopyWithPlaceholder()
          ? _value.coverId
          // ignore: cast_nullable_to_non_nullable
          : coverId as String?,
      durationMs: durationMs == const $CopyWithPlaceholder()
          ? _value.durationMs
          // ignore: cast_nullable_to_non_nullable
          : durationMs as int?,
      songId: songId == const $CopyWithPlaceholder()
          ? _value.songId
          // ignore: cast_nullable_to_non_nullable
          : songId as String,
      title: title == const $CopyWithPlaceholder()
          ? _value.title
          // ignore: cast_nullable_to_non_nullable
          : title as String,
      uid: uid == const $CopyWithPlaceholder()
          ? _value.uid
          // ignore: cast_nullable_to_non_nullable
          : uid as int,
    );
  }
}

extension $QueueItemCopyWith on QueueItem {
  /// Returns a callable class that can be used as follows: `instanceOfQueueItem.copyWith(...)` or like so:`instanceOfQueueItem.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueItemCWProxy get copyWith => _$QueueItemCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueItem _$QueueItemFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueItem', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['songId', 'title', 'uid']);
      final val = QueueItem(
        album: $checkedConvert('album', (v) => v as String?),
        artist: $checkedConvert('artist', (v) => v as String?),
        coverId: $checkedConvert('coverId', (v) => v as String?),
        durationMs: $checkedConvert('durationMs', (v) => (v as num?)?.toInt()),
        songId: $checkedConvert('songId', (v) => v as String),
        title: $checkedConvert('title', (v) => v as String),
        uid: $checkedConvert('uid', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$QueueItemToJson(QueueItem instance) => <String, dynamic>{
  'album': ?instance.album,
  'artist': ?instance.artist,
  'coverId': ?instance.coverId,
  'durationMs': ?instance.durationMs,
  'songId': instance.songId,
  'title': instance.title,
  'uid': instance.uid,
};
