// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_event.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueEventCWProxy {
  QueueEvent data(QueueChange data);

  QueueEvent seq(int seq);

  QueueEvent type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueEvent call({QueueChange data, int seq, String type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueEvent.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueEvent.copyWith.fieldName(...)`
class _$QueueEventCWProxyImpl implements _$QueueEventCWProxy {
  const _$QueueEventCWProxyImpl(this._value);

  final QueueEvent _value;

  @override
  QueueEvent data(QueueChange data) => this(data: data);

  @override
  QueueEvent seq(int seq) => this(seq: seq);

  @override
  QueueEvent type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueEvent(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueEvent(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueEvent call({
    Object? data = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return QueueEvent(
      data: data == const $CopyWithPlaceholder()
          ? _value.data
          // ignore: cast_nullable_to_non_nullable
          : data as QueueChange,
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

extension $QueueEventCopyWith on QueueEvent {
  /// Returns a callable class that can be used as follows: `instanceOfQueueEvent.copyWith(...)` or like so:`instanceOfQueueEvent.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueEventCWProxy get copyWith => _$QueueEventCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueEvent _$QueueEventFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueEvent', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['data', 'seq', 'type']);
      final val = QueueEvent(
        data: $checkedConvert(
          'data',
          (v) => QueueChange.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$QueueEventToJson(QueueEvent instance) =>
    <String, dynamic>{
      'data': instance.data.toJson(),
      'seq': instance.seq,
      'type': instance.type,
    };
