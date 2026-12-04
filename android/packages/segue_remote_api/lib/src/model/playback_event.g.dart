// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'playback_event.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PlaybackEventCWProxy {
  PlaybackEvent data(PlaybackState data);

  PlaybackEvent seq(int seq);

  PlaybackEvent type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaybackEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaybackEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaybackEvent call({PlaybackState data, int seq, String type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPlaybackEvent.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPlaybackEvent.copyWith.fieldName(...)`
class _$PlaybackEventCWProxyImpl implements _$PlaybackEventCWProxy {
  const _$PlaybackEventCWProxyImpl(this._value);

  final PlaybackEvent _value;

  @override
  PlaybackEvent data(PlaybackState data) => this(data: data);

  @override
  PlaybackEvent seq(int seq) => this(seq: seq);

  @override
  PlaybackEvent type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaybackEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaybackEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaybackEvent call({
    Object? data = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return PlaybackEvent(
      data: data == const $CopyWithPlaceholder()
          ? _value.data
          // ignore: cast_nullable_to_non_nullable
          : data as PlaybackState,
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

extension $PlaybackEventCopyWith on PlaybackEvent {
  /// Returns a callable class that can be used as follows: `instanceOfPlaybackEvent.copyWith(...)` or like so:`instanceOfPlaybackEvent.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PlaybackEventCWProxy get copyWith => _$PlaybackEventCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PlaybackEvent _$PlaybackEventFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PlaybackEvent', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['data', 'seq', 'type']);
      final val = PlaybackEvent(
        data: $checkedConvert(
          'data',
          (v) => PlaybackState.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$PlaybackEventToJson(PlaybackEvent instance) =>
    <String, dynamic>{
      'data': instance.data.toJson(),
      'seq': instance.seq,
      'type': instance.type,
    };
