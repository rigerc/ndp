// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'snapshot.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SnapshotCWProxy {
  Snapshot library_(LibraryState library_);

  Snapshot nowPlaying(NowPlaying nowPlaying);

  Snapshot playback(PlaybackState playback);

  Snapshot queue(QueueState queue);

  Snapshot seq(int seq);

  Snapshot serverConnected(bool serverConnected);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Snapshot(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Snapshot(...).copyWith(id: 12, name: "My name")
  /// ````
  Snapshot call({
    LibraryState library_,
    NowPlaying nowPlaying,
    PlaybackState playback,
    QueueState queue,
    int seq,
    bool serverConnected,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSnapshot.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSnapshot.copyWith.fieldName(...)`
class _$SnapshotCWProxyImpl implements _$SnapshotCWProxy {
  const _$SnapshotCWProxyImpl(this._value);

  final Snapshot _value;

  @override
  Snapshot library_(LibraryState library_) => this(library_: library_);

  @override
  Snapshot nowPlaying(NowPlaying nowPlaying) => this(nowPlaying: nowPlaying);

  @override
  Snapshot playback(PlaybackState playback) => this(playback: playback);

  @override
  Snapshot queue(QueueState queue) => this(queue: queue);

  @override
  Snapshot seq(int seq) => this(seq: seq);

  @override
  Snapshot serverConnected(bool serverConnected) =>
      this(serverConnected: serverConnected);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Snapshot(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Snapshot(...).copyWith(id: 12, name: "My name")
  /// ````
  Snapshot call({
    Object? library_ = const $CopyWithPlaceholder(),
    Object? nowPlaying = const $CopyWithPlaceholder(),
    Object? playback = const $CopyWithPlaceholder(),
    Object? queue = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? serverConnected = const $CopyWithPlaceholder(),
  }) {
    return Snapshot(
      library_: library_ == const $CopyWithPlaceholder()
          ? _value.library_
          // ignore: cast_nullable_to_non_nullable
          : library_ as LibraryState,
      nowPlaying: nowPlaying == const $CopyWithPlaceholder()
          ? _value.nowPlaying
          // ignore: cast_nullable_to_non_nullable
          : nowPlaying as NowPlaying,
      playback: playback == const $CopyWithPlaceholder()
          ? _value.playback
          // ignore: cast_nullable_to_non_nullable
          : playback as PlaybackState,
      queue: queue == const $CopyWithPlaceholder()
          ? _value.queue
          // ignore: cast_nullable_to_non_nullable
          : queue as QueueState,
      seq: seq == const $CopyWithPlaceholder()
          ? _value.seq
          // ignore: cast_nullable_to_non_nullable
          : seq as int,
      serverConnected: serverConnected == const $CopyWithPlaceholder()
          ? _value.serverConnected
          // ignore: cast_nullable_to_non_nullable
          : serverConnected as bool,
    );
  }
}

extension $SnapshotCopyWith on Snapshot {
  /// Returns a callable class that can be used as follows: `instanceOfSnapshot.copyWith(...)` or like so:`instanceOfSnapshot.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SnapshotCWProxy get copyWith => _$SnapshotCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Snapshot _$SnapshotFromJson(Map<String, dynamic> json) =>
    $checkedCreate('Snapshot', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'library',
          'nowPlaying',
          'playback',
          'queue',
          'seq',
          'serverConnected',
        ],
      );
      final val = Snapshot(
        library_: $checkedConvert(
          'library',
          (v) => LibraryState.fromJson(v as Map<String, dynamic>),
        ),
        nowPlaying: $checkedConvert(
          'nowPlaying',
          (v) => NowPlaying.fromJson(v as Map<String, dynamic>),
        ),
        playback: $checkedConvert(
          'playback',
          (v) => PlaybackState.fromJson(v as Map<String, dynamic>),
        ),
        queue: $checkedConvert(
          'queue',
          (v) => QueueState.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        serverConnected: $checkedConvert('serverConnected', (v) => v as bool),
      );
      return val;
    }, fieldKeyMap: const {'library_': 'library'});

Map<String, dynamic> _$SnapshotToJson(Snapshot instance) => <String, dynamic>{
  'library': instance.library_.toJson(),
  'nowPlaying': instance.nowPlaying.toJson(),
  'playback': instance.playback.toJson(),
  'queue': instance.queue.toJson(),
  'seq': instance.seq,
  'serverConnected': instance.serverConnected,
};
