// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'now_playing_event.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$NowPlayingEventCWProxy {
  NowPlayingEvent data(NowPlaying data);

  NowPlayingEvent seq(int seq);

  NowPlayingEvent type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `NowPlayingEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// NowPlayingEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  NowPlayingEvent call({NowPlaying data, int seq, String type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfNowPlayingEvent.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfNowPlayingEvent.copyWith.fieldName(...)`
class _$NowPlayingEventCWProxyImpl implements _$NowPlayingEventCWProxy {
  const _$NowPlayingEventCWProxyImpl(this._value);

  final NowPlayingEvent _value;

  @override
  NowPlayingEvent data(NowPlaying data) => this(data: data);

  @override
  NowPlayingEvent seq(int seq) => this(seq: seq);

  @override
  NowPlayingEvent type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `NowPlayingEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// NowPlayingEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  NowPlayingEvent call({
    Object? data = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return NowPlayingEvent(
      data: data == const $CopyWithPlaceholder()
          ? _value.data
          // ignore: cast_nullable_to_non_nullable
          : data as NowPlaying,
      seq: seq == const $CopyWithPlaceholder()
          ? _value.seq
          // ignore: cast_nullable_to_non_nullable
          : seq as int,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as String,
    );
  }
}

extension $NowPlayingEventCopyWith on NowPlayingEvent {
  /// Returns a callable class that can be used as follows: `instanceOfNowPlayingEvent.copyWith(...)` or like so:`instanceOfNowPlayingEvent.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$NowPlayingEventCWProxy get copyWith => _$NowPlayingEventCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

NowPlayingEvent _$NowPlayingEventFromJson(Map<String, dynamic> json) =>
    $checkedCreate('NowPlayingEvent', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['data', 'seq', 'type']);
      final val = NowPlayingEvent(
        data: $checkedConvert(
          'data',
          (v) => NowPlaying.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$NowPlayingEventToJson(NowPlayingEvent instance) =>
    <String, dynamic>{
      'data': instance.data.toJson(),
      'seq': instance.seq,
      'type': instance.type,
    };
