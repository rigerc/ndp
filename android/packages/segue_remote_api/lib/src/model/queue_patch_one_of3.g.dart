// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch_one_of3.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchOneOf3CWProxy {
  QueuePatchOneOf3 current(int? current);

  QueuePatchOneOf3 from(int from);

  QueuePatchOneOf3 op(QueuePatchOneOf3OpEnum op);

  QueuePatchOneOf3 to(int to);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf3(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf3(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf3 call({
    int? current,
    int from,
    QueuePatchOneOf3OpEnum op,
    int to,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatchOneOf3.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatchOneOf3.copyWith.fieldName(...)`
class _$QueuePatchOneOf3CWProxyImpl implements _$QueuePatchOneOf3CWProxy {
  const _$QueuePatchOneOf3CWProxyImpl(this._value);

  final QueuePatchOneOf3 _value;

  @override
  QueuePatchOneOf3 current(int? current) => this(current: current);

  @override
  QueuePatchOneOf3 from(int from) => this(from: from);

  @override
  QueuePatchOneOf3 op(QueuePatchOneOf3OpEnum op) => this(op: op);

  @override
  QueuePatchOneOf3 to(int to) => this(to: to);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf3(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf3(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf3 call({
    Object? current = const $CopyWithPlaceholder(),
    Object? from = const $CopyWithPlaceholder(),
    Object? op = const $CopyWithPlaceholder(),
    Object? to = const $CopyWithPlaceholder(),
  }) {
    return QueuePatchOneOf3(
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as int?,
      from: from == const $CopyWithPlaceholder()
          ? _value.from
          // ignore: cast_nullable_to_non_nullable
          : from as int,
      op: op == const $CopyWithPlaceholder()
          ? _value.op
          // ignore: cast_nullable_to_non_nullable
          : op as QueuePatchOneOf3OpEnum,
      to: to == const $CopyWithPlaceholder()
          ? _value.to
          // ignore: cast_nullable_to_non_nullable
          : to as int,
    );
  }
}

extension $QueuePatchOneOf3CopyWith on QueuePatchOneOf3 {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatchOneOf3.copyWith(...)` or like so:`instanceOfQueuePatchOneOf3.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchOneOf3CWProxy get copyWith => _$QueuePatchOneOf3CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatchOneOf3 _$QueuePatchOneOf3FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueuePatchOneOf3', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['from', 'op', 'to']);
      final val = QueuePatchOneOf3(
        current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
        from: $checkedConvert('from', (v) => (v as num).toInt()),
        op: $checkedConvert(
          'op',
          (v) => $enumDecode(_$QueuePatchOneOf3OpEnumEnumMap, v),
        ),
        to: $checkedConvert('to', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$QueuePatchOneOf3ToJson(QueuePatchOneOf3 instance) =>
    <String, dynamic>{
      'current': ?instance.current,
      'from': instance.from,
      'op': _$QueuePatchOneOf3OpEnumEnumMap[instance.op]!,
      'to': instance.to,
    };

const _$QueuePatchOneOf3OpEnumEnumMap = {QueuePatchOneOf3OpEnum.move: 'move'};
