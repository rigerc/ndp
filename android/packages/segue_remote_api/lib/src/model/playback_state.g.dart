// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'playback_state.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PlaybackStateCWProxy {
  PlaybackState buffering(bool buffering);

  PlaybackState durationMs(int? durationMs);

  PlaybackState format(AudioFormat? format);

  PlaybackState output(CurrentOutput output);

  PlaybackState position(PositionAnchor position);

  PlaybackState repeat(RepeatMode repeat);

  PlaybackState shuffle(bool shuffle);

  PlaybackState status(PlayStatus status);

  PlaybackState volume(int volume);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaybackState(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaybackState(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaybackState call({
    bool buffering,
    int? durationMs,
    AudioFormat? format,
    CurrentOutput output,
    PositionAnchor position,
    RepeatMode repeat,
    bool shuffle,
    PlayStatus status,
    int volume,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPlaybackState.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPlaybackState.copyWith.fieldName(...)`
class _$PlaybackStateCWProxyImpl implements _$PlaybackStateCWProxy {
  const _$PlaybackStateCWProxyImpl(this._value);

  final PlaybackState _value;

  @override
  PlaybackState buffering(bool buffering) => this(buffering: buffering);

  @override
  PlaybackState durationMs(int? durationMs) => this(durationMs: durationMs);

  @override
  PlaybackState format(AudioFormat? format) => this(format: format);

  @override
  PlaybackState output(CurrentOutput output) => this(output: output);

  @override
  PlaybackState position(PositionAnchor position) => this(position: position);

  @override
  PlaybackState repeat(RepeatMode repeat) => this(repeat: repeat);

  @override
  PlaybackState shuffle(bool shuffle) => this(shuffle: shuffle);

  @override
  PlaybackState status(PlayStatus status) => this(status: status);

  @override
  PlaybackState volume(int volume) => this(volume: volume);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaybackState(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaybackState(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaybackState call({
    Object? buffering = const $CopyWithPlaceholder(),
    Object? durationMs = const $CopyWithPlaceholder(),
    Object? format = const $CopyWithPlaceholder(),
    Object? output = const $CopyWithPlaceholder(),
    Object? position = const $CopyWithPlaceholder(),
    Object? repeat = const $CopyWithPlaceholder(),
    Object? shuffle = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? volume = const $CopyWithPlaceholder(),
  }) {
    return PlaybackState(
      buffering: buffering == const $CopyWithPlaceholder()
          ? _value.buffering
          // ignore: cast_nullable_to_non_nullable
          : buffering as bool,
      durationMs: durationMs == const $CopyWithPlaceholder()
          ? _value.durationMs
          // ignore: cast_nullable_to_non_nullable
          : durationMs as int?,
      format: format == const $CopyWithPlaceholder()
          ? _value.format
          // ignore: cast_nullable_to_non_nullable
          : format as AudioFormat?,
      output: output == const $CopyWithPlaceholder()
          ? _value.output
          // ignore: cast_nullable_to_non_nullable
          : output as CurrentOutput,
      position: position == const $CopyWithPlaceholder()
          ? _value.position
          // ignore: cast_nullable_to_non_nullable
          : position as PositionAnchor,
      repeat: repeat == const $CopyWithPlaceholder()
          ? _value.repeat
          // ignore: cast_nullable_to_non_nullable
          : repeat as RepeatMode,
      shuffle: shuffle == const $CopyWithPlaceholder()
          ? _value.shuffle
          // ignore: cast_nullable_to_non_nullable
          : shuffle as bool,
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as PlayStatus,
      volume: volume == const $CopyWithPlaceholder()
          ? _value.volume
          // ignore: cast_nullable_to_non_nullable
          : volume as int,
    );
  }
}

extension $PlaybackStateCopyWith on PlaybackState {
  /// Returns a callable class that can be used as follows: `instanceOfPlaybackState.copyWith(...)` or like so:`instanceOfPlaybackState.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PlaybackStateCWProxy get copyWith => _$PlaybackStateCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PlaybackState _$PlaybackStateFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PlaybackState', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'buffering',
          'output',
          'position',
          'repeat',
          'shuffle',
          'status',
          'volume',
        ],
      );
      final val = PlaybackState(
        buffering: $checkedConvert('buffering', (v) => v as bool),
        durationMs: $checkedConvert('durationMs', (v) => (v as num?)?.toInt()),
        format: $checkedConvert(
          'format',
          (v) => v == null
              ? null
              : AudioFormat.fromJson(v as Map<String, dynamic>),
        ),
        output: $checkedConvert(
          'output',
          (v) => CurrentOutput.fromJson(v as Map<String, dynamic>),
        ),
        position: $checkedConvert(
          'position',
          (v) => PositionAnchor.fromJson(v as Map<String, dynamic>),
        ),
        repeat: $checkedConvert(
          'repeat',
          (v) => $enumDecode(_$RepeatModeEnumMap, v),
        ),
        shuffle: $checkedConvert('shuffle', (v) => v as bool),
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$PlayStatusEnumMap, v),
        ),
        volume: $checkedConvert('volume', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$PlaybackStateToJson(PlaybackState instance) =>
    <String, dynamic>{
      'buffering': instance.buffering,
      'durationMs': ?instance.durationMs,
      'format': ?instance.format?.toJson(),
      'output': instance.output.toJson(),
      'position': instance.position.toJson(),
      'repeat': _$RepeatModeEnumMap[instance.repeat]!,
      'shuffle': instance.shuffle,
      'status': _$PlayStatusEnumMap[instance.status]!,
      'volume': instance.volume,
    };

const _$RepeatModeEnumMap = {
  RepeatMode.off: 'off',
  RepeatMode.all: 'all',
  RepeatMode.one: 'one',
};

const _$PlayStatusEnumMap = {
  PlayStatus.playing: 'playing',
  PlayStatus.paused: 'paused',
  PlayStatus.stopped: 'stopped',
};
