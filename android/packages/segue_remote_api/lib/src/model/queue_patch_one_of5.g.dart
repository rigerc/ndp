// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch_one_of5.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchOneOf5CWProxy {
  QueuePatchOneOf5 op(QueuePatchOneOf5OpEnum op);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf5(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf5(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf5 call({QueuePatchOneOf5OpEnum op});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatchOneOf5.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatchOneOf5.copyWith.fieldName(...)`
class _$QueuePatchOneOf5CWProxyImpl implements _$QueuePatchOneOf5CWProxy {
  const _$QueuePatchOneOf5CWProxyImpl(this._value);

  final QueuePatchOneOf5 _value;

  @override
  QueuePatchOneOf5 op(QueuePatchOneOf5OpEnum op) => this(op: op);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf5(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf5(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf5 call({Object? op = const $CopyWithPlaceholder()}) {
    return QueuePatchOneOf5(
      op: op == const $CopyWithPlaceholder()
          ? _value.op
          // ignore: cast_nullable_to_non_nullable
          : op as QueuePatchOneOf5OpEnum,
    );
  }
}

extension $QueuePatchOneOf5CopyWith on QueuePatchOneOf5 {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatchOneOf5.copyWith(...)` or like so:`instanceOfQueuePatchOneOf5.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchOneOf5CWProxy get copyWith => _$QueuePatchOneOf5CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatchOneOf5 _$QueuePatchOneOf5FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueuePatchOneOf5', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['op']);
      final val = QueuePatchOneOf5(
        op: $checkedConvert(
          'op',
          (v) => $enumDecode(_$QueuePatchOneOf5OpEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueuePatchOneOf5ToJson(QueuePatchOneOf5 instance) =>
    <String, dynamic>{'op': _$QueuePatchOneOf5OpEnumEnumMap[instance.op]!};

const _$QueuePatchOneOf5OpEnumEnumMap = {QueuePatchOneOf5OpEnum.meta: 'meta'};
