// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mode_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ModeRequestCWProxy {
  ModeRequest repeat(RepeatMode? repeat);

  ModeRequest shuffle(bool? shuffle);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ModeRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ModeRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  ModeRequest call({RepeatMode? repeat, bool? shuffle});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfModeRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfModeRequest.copyWith.fieldName(...)`
class _$ModeRequestCWProxyImpl implements _$ModeRequestCWProxy {
  const _$ModeRequestCWProxyImpl(this._value);

  final ModeRequest _value;

  @override
  ModeRequest repeat(RepeatMode? repeat) => this(repeat: repeat);

  @override
  ModeRequest shuffle(bool? shuffle) => this(shuffle: shuffle);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ModeRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ModeRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  ModeRequest call({
    Object? repeat = const $CopyWithPlaceholder(),
    Object? shuffle = const $CopyWithPlaceholder(),
  }) {
    return ModeRequest(
      repeat: repeat == const $CopyWithPlaceholder()
          ? _value.repeat
          // ignore: cast_nullable_to_non_nullable
          : repeat as RepeatMode?,
      shuffle: shuffle == const $CopyWithPlaceholder()
          ? _value.shuffle
          // ignore: cast_nullable_to_non_nullable
          : shuffle as bool?,
    );
  }
}

extension $ModeRequestCopyWith on ModeRequest {
  /// Returns a callable class that can be used as follows: `instanceOfModeRequest.copyWith(...)` or like so:`instanceOfModeRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ModeRequestCWProxy get copyWith => _$ModeRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ModeRequest _$ModeRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('ModeRequest', json, ($checkedConvert) {
      final val = ModeRequest(
        repeat: $checkedConvert(
          'repeat',
          (v) => $enumDecodeNullable(_$RepeatModeEnumMap, v),
        ),
        shuffle: $checkedConvert('shuffle', (v) => v as bool?),
      );
      return val;
    });

Map<String, dynamic> _$ModeRequestToJson(ModeRequest instance) =>
    <String, dynamic>{
      'repeat': ?_$RepeatModeEnumMap[instance.repeat],
      'shuffle': ?instance.shuffle,
    };

const _$RepeatModeEnumMap = {
  RepeatMode.off: 'off',
  RepeatMode.all: 'all',
  RepeatMode.one: 'one',
};
