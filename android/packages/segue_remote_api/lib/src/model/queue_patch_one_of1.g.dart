// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch_one_of1.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchOneOf1CWProxy {
  QueuePatchOneOf1 current(int? current);

  QueuePatchOneOf1 index(int index);

  QueuePatchOneOf1 items(List<QueueItem> items);

  QueuePatchOneOf1 op(QueuePatchOneOf1OpEnum op);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf1 call({
    int? current,
    int index,
    List<QueueItem> items,
    QueuePatchOneOf1OpEnum op,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatchOneOf1.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatchOneOf1.copyWith.fieldName(...)`
class _$QueuePatchOneOf1CWProxyImpl implements _$QueuePatchOneOf1CWProxy {
  const _$QueuePatchOneOf1CWProxyImpl(this._value);

  final QueuePatchOneOf1 _value;

  @override
  QueuePatchOneOf1 current(int? current) => this(current: current);

  @override
  QueuePatchOneOf1 index(int index) => this(index: index);

  @override
  QueuePatchOneOf1 items(List<QueueItem> items) => this(items: items);

  @override
  QueuePatchOneOf1 op(QueuePatchOneOf1OpEnum op) => this(op: op);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf1 call({
    Object? current = const $CopyWithPlaceholder(),
    Object? index = const $CopyWithPlaceholder(),
    Object? items = const $CopyWithPlaceholder(),
    Object? op = const $CopyWithPlaceholder(),
  }) {
    return QueuePatchOneOf1(
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as int?,
      index: index == const $CopyWithPlaceholder()
          ? _value.index
          // ignore: cast_nullable_to_non_nullable
          : index as int,
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<QueueItem>,
      op: op == const $CopyWithPlaceholder()
          ? _value.op
          // ignore: cast_nullable_to_non_nullable
          : op as QueuePatchOneOf1OpEnum,
    );
  }
}

extension $QueuePatchOneOf1CopyWith on QueuePatchOneOf1 {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatchOneOf1.copyWith(...)` or like so:`instanceOfQueuePatchOneOf1.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchOneOf1CWProxy get copyWith => _$QueuePatchOneOf1CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatchOneOf1 _$QueuePatchOneOf1FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueuePatchOneOf1', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['index', 'items', 'op']);
      final val = QueuePatchOneOf1(
        current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
        index: $checkedConvert('index', (v) => (v as num).toInt()),
        items: $checkedConvert(
          'items',
          (v) => (v as List<dynamic>)
              .map((e) => QueueItem.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        op: $checkedConvert(
          'op',
          (v) => $enumDecode(_$QueuePatchOneOf1OpEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueuePatchOneOf1ToJson(QueuePatchOneOf1 instance) =>
    <String, dynamic>{
      'current': ?instance.current,
      'index': instance.index,
      'items': instance.items.map((e) => e.toJson()).toList(),
      'op': _$QueuePatchOneOf1OpEnumEnumMap[instance.op]!,
    };

const _$QueuePatchOneOf1OpEnumEnumMap = {
  QueuePatchOneOf1OpEnum.insert: 'insert',
};
