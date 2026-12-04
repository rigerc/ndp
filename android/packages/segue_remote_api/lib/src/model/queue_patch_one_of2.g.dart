// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch_one_of2.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchOneOf2CWProxy {
  QueuePatchOneOf2 current(int? current);

  QueuePatchOneOf2 index(int index);

  QueuePatchOneOf2 op(QueuePatchOneOf2OpEnum op);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf2(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf2(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf2 call({int? current, int index, QueuePatchOneOf2OpEnum op});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatchOneOf2.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatchOneOf2.copyWith.fieldName(...)`
class _$QueuePatchOneOf2CWProxyImpl implements _$QueuePatchOneOf2CWProxy {
  const _$QueuePatchOneOf2CWProxyImpl(this._value);

  final QueuePatchOneOf2 _value;

  @override
  QueuePatchOneOf2 current(int? current) => this(current: current);

  @override
  QueuePatchOneOf2 index(int index) => this(index: index);

  @override
  QueuePatchOneOf2 op(QueuePatchOneOf2OpEnum op) => this(op: op);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf2(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf2(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf2 call({
    Object? current = const $CopyWithPlaceholder(),
    Object? index = const $CopyWithPlaceholder(),
    Object? op = const $CopyWithPlaceholder(),
  }) {
    return QueuePatchOneOf2(
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as int?,
      index: index == const $CopyWithPlaceholder()
          ? _value.index
          // ignore: cast_nullable_to_non_nullable
          : index as int,
      op: op == const $CopyWithPlaceholder()
          ? _value.op
          // ignore: cast_nullable_to_non_nullable
          : op as QueuePatchOneOf2OpEnum,
    );
  }
}

extension $QueuePatchOneOf2CopyWith on QueuePatchOneOf2 {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatchOneOf2.copyWith(...)` or like so:`instanceOfQueuePatchOneOf2.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchOneOf2CWProxy get copyWith => _$QueuePatchOneOf2CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatchOneOf2 _$QueuePatchOneOf2FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueuePatchOneOf2', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['index', 'op']);
      final val = QueuePatchOneOf2(
        current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
        index: $checkedConvert('index', (v) => (v as num).toInt()),
        op: $checkedConvert(
          'op',
          (v) => $enumDecode(_$QueuePatchOneOf2OpEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueuePatchOneOf2ToJson(QueuePatchOneOf2 instance) =>
    <String, dynamic>{
      'current': ?instance.current,
      'index': instance.index,
      'op': _$QueuePatchOneOf2OpEnumEnumMap[instance.op]!,
    };

const _$QueuePatchOneOf2OpEnumEnumMap = {
  QueuePatchOneOf2OpEnum.remove: 'remove',
};
