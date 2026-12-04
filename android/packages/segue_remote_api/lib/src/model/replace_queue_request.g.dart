// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replace_queue_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ReplaceQueueRequestCWProxy {
  ReplaceQueueRequest play(bool? play);

  ReplaceQueueRequest source_(QueueSource source_);

  ReplaceQueueRequest startIndex(int? startIndex);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ReplaceQueueRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ReplaceQueueRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  ReplaceQueueRequest call({bool? play, QueueSource source_, int? startIndex});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfReplaceQueueRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfReplaceQueueRequest.copyWith.fieldName(...)`
class _$ReplaceQueueRequestCWProxyImpl implements _$ReplaceQueueRequestCWProxy {
  const _$ReplaceQueueRequestCWProxyImpl(this._value);

  final ReplaceQueueRequest _value;

  @override
  ReplaceQueueRequest play(bool? play) => this(play: play);

  @override
  ReplaceQueueRequest source_(QueueSource source_) => this(source_: source_);

  @override
  ReplaceQueueRequest startIndex(int? startIndex) =>
      this(startIndex: startIndex);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ReplaceQueueRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ReplaceQueueRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  ReplaceQueueRequest call({
    Object? play = const $CopyWithPlaceholder(),
    Object? source_ = const $CopyWithPlaceholder(),
    Object? startIndex = const $CopyWithPlaceholder(),
  }) {
    return ReplaceQueueRequest(
      play: play == const $CopyWithPlaceholder()
          ? _value.play
          // ignore: cast_nullable_to_non_nullable
          : play as bool?,
      source_: source_ == const $CopyWithPlaceholder()
          ? _value.source_
          // ignore: cast_nullable_to_non_nullable
          : source_ as QueueSource,
      startIndex: startIndex == const $CopyWithPlaceholder()
          ? _value.startIndex
          // ignore: cast_nullable_to_non_nullable
          : startIndex as int?,
    );
  }
}

extension $ReplaceQueueRequestCopyWith on ReplaceQueueRequest {
  /// Returns a callable class that can be used as follows: `instanceOfReplaceQueueRequest.copyWith(...)` or like so:`instanceOfReplaceQueueRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ReplaceQueueRequestCWProxy get copyWith =>
      _$ReplaceQueueRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplaceQueueRequest _$ReplaceQueueRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('ReplaceQueueRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['source']);
      final val = ReplaceQueueRequest(
        play: $checkedConvert('play', (v) => v as bool?),
        source_: $checkedConvert(
          'source',
          (v) => QueueSource.fromJson(v as Map<String, dynamic>),
        ),
        startIndex: $checkedConvert('startIndex', (v) => (v as num?)?.toInt()),
      );
      return val;
    }, fieldKeyMap: const {'source_': 'source'});

Map<String, dynamic> _$ReplaceQueueRequestToJson(
  ReplaceQueueRequest instance,
) => <String, dynamic>{
  'play': ?instance.play,
  'source': instance.source_.toJson(),
  'startIndex': ?instance.startIndex,
};
