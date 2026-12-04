// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch_one_of4.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchOneOf4CWProxy {
  QueuePatchOneOf4 index(int? index);

  QueuePatchOneOf4 op(QueuePatchOneOf4OpEnum op);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf4(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf4(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf4 call({int? index, QueuePatchOneOf4OpEnum op});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatchOneOf4.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatchOneOf4.copyWith.fieldName(...)`
class _$QueuePatchOneOf4CWProxyImpl implements _$QueuePatchOneOf4CWProxy {
  const _$QueuePatchOneOf4CWProxyImpl(this._value);

  final QueuePatchOneOf4 _value;

  @override
  QueuePatchOneOf4 index(int? index) => this(index: index);

  @override
  QueuePatchOneOf4 op(QueuePatchOneOf4OpEnum op) => this(op: op);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf4(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf4(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf4 call({
    Object? index = const $CopyWithPlaceholder(),
    Object? op = const $CopyWithPlaceholder(),
  }) {
    return QueuePatchOneOf4(
      index: index == const $CopyWithPlaceholder()
          ? _value.index
          // ignore: cast_nullable_to_non_nullable
          : index as int?,
      op: op == const $CopyWithPlaceholder()
          ? _value.op
          // ignore: cast_nullable_to_non_nullable
          : op as QueuePatchOneOf4OpEnum,
    );
  }
}

extension $QueuePatchOneOf4CopyWith on QueuePatchOneOf4 {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatchOneOf4.copyWith(...)` or like so:`instanceOfQueuePatchOneOf4.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchOneOf4CWProxy get copyWith => _$QueuePatchOneOf4CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatchOneOf4 _$QueuePatchOneOf4FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueuePatchOneOf4', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['op']);
      final val = QueuePatchOneOf4(
        index: $checkedConvert('index', (v) => (v as num?)?.toInt()),
        op: $checkedConvert(
          'op',
          (v) => $enumDecode(_$QueuePatchOneOf4OpEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueuePatchOneOf4ToJson(QueuePatchOneOf4 instance) =>
    <String, dynamic>{
      'index': ?instance.index,
      'op': _$QueuePatchOneOf4OpEnumEnumMap[instance.op]!,
    };

const _$QueuePatchOneOf4OpEnumEnumMap = {
  QueuePatchOneOf4OpEnum.current: 'current',
};
