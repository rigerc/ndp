// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'now_playing.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$NowPlayingCWProxy {
  NowPlaying coverId(String? coverId);

  NowPlaying queueUid(int? queueUid);

  NowPlaying song(SongInfo? song);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `NowPlaying(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// NowPlaying(...).copyWith(id: 12, name: "My name")
  /// ````
  NowPlaying call({String? coverId, int? queueUid, SongInfo? song});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfNowPlaying.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfNowPlaying.copyWith.fieldName(...)`
class _$NowPlayingCWProxyImpl implements _$NowPlayingCWProxy {
  const _$NowPlayingCWProxyImpl(this._value);

  final NowPlaying _value;

  @override
  NowPlaying coverId(String? coverId) => this(coverId: coverId);

  @override
  NowPlaying queueUid(int? queueUid) => this(queueUid: queueUid);

  @override
  NowPlaying song(SongInfo? song) => this(song: song);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `NowPlaying(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// NowPlaying(...).copyWith(id: 12, name: "My name")
  /// ````
  NowPlaying call({
    Object? coverId = const $CopyWithPlaceholder(),
    Object? queueUid = const $CopyWithPlaceholder(),
    Object? song = const $CopyWithPlaceholder(),
  }) {
    return NowPlaying(
      coverId: coverId == const $CopyWithPlaceholder()
          ? _value.coverId
          // ignore: cast_nullable_to_non_nullable
          : coverId as String?,
      queueUid: queueUid == const $CopyWithPlaceholder()
          ? _value.queueUid
          // ignore: cast_nullable_to_non_nullable
          : queueUid as int?,
      song: song == const $CopyWithPlaceholder()
          ? _value.song
          // ignore: cast_nullable_to_non_nullable
          : song as SongInfo?,
    );
  }
}

extension $NowPlayingCopyWith on NowPlaying {
  /// Returns a callable class that can be used as follows: `instanceOfNowPlaying.copyWith(...)` or like so:`instanceOfNowPlaying.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$NowPlayingCWProxy get copyWith => _$NowPlayingCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

NowPlaying _$NowPlayingFromJson(Map<String, dynamic> json) =>
    $checkedCreate('NowPlaying', json, ($checkedConvert) {
      final val = NowPlaying(
        coverId: $checkedConvert('coverId', (v) => v as String?),
        queueUid: $checkedConvert('queueUid', (v) => (v as num?)?.toInt()),
        song: $checkedConvert(
          'song',
          (v) =>
              v == null ? null : SongInfo.fromJson(v as Map<String, dynamic>),
        ),
      );
      return val;
    });

Map<String, dynamic> _$NowPlayingToJson(NowPlaying instance) =>
    <String, dynamic>{
      'coverId': ?instance.coverId,
      'queueUid': ?instance.queueUid,
      'song': ?instance.song?.toJson(),
    };
