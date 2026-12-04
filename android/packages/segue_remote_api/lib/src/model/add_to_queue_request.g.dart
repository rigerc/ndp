// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'add_to_queue_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$AddToQueueRequestCWProxy {
  AddToQueueRequest position(QueuePosition position);

  AddToQueueRequest source_(QueueSource source_);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AddToQueueRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AddToQueueRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  AddToQueueRequest call({QueuePosition position, QueueSource source_});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfAddToQueueRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfAddToQueueRequest.copyWith.fieldName(...)`
class _$AddToQueueRequestCWProxyImpl implements _$AddToQueueRequestCWProxy {
  const _$AddToQueueRequestCWProxyImpl(this._value);

  final AddToQueueRequest _value;

  @override
  AddToQueueRequest position(QueuePosition position) =>
      this(position: position);

  @override
  AddToQueueRequest source_(QueueSource source_) => this(source_: source_);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `AddToQueueRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// AddToQueueRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  AddToQueueRequest call({
    Object? position = const $CopyWithPlaceholder(),
    Object? source_ = const $CopyWithPlaceholder(),
  }) {
    return AddToQueueRequest(
      position: position == const $CopyWithPlaceholder()
          ? _value.position
          // ignore: cast_nullable_to_non_nullable
          : position as QueuePosition,
      source_: source_ == const $CopyWithPlaceholder()
          ? _value.source_
          // ignore: cast_nullable_to_non_nullable
          : source_ as QueueSource,
    );
  }
}

extension $AddToQueueRequestCopyWith on AddToQueueRequest {
  /// Returns a callable class that can be used as follows: `instanceOfAddToQueueRequest.copyWith(...)` or like so:`instanceOfAddToQueueRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$AddToQueueRequestCWProxy get copyWith =>
      _$AddToQueueRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AddToQueueRequest _$AddToQueueRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('AddToQueueRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['position', 'source']);
      final val = AddToQueueRequest(
        position: $checkedConvert(
          'position',
          (v) => $enumDecode(_$QueuePositionEnumMap, v),
        ),
        source_: $checkedConvert(
          'source',
          (v) => QueueSource.fromJson(v as Map<String, dynamic>),
        ),
      );
      return val;
    }, fieldKeyMap: const {'source_': 'source'});

Map<String, dynamic> _$AddToQueueRequestToJson(AddToQueueRequest instance) =>
    <String, dynamic>{
      'position': _$QueuePositionEnumMap[instance.position]!,
      'source': instance.source_.toJson(),
    };

const _$QueuePositionEnumMap = {
  QueuePosition.next: 'next',
  QueuePosition.last: 'last',
};
