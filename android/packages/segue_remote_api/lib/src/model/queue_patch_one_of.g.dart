// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch_one_of.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchOneOfCWProxy {
  QueuePatchOneOf current(int? current);

  QueuePatchOneOf items(List<QueueItem> items);

  QueuePatchOneOf op(QueuePatchOneOfOpEnum op);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf call({
    int? current,
    List<QueueItem> items,
    QueuePatchOneOfOpEnum op,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatchOneOf.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatchOneOf.copyWith.fieldName(...)`
class _$QueuePatchOneOfCWProxyImpl implements _$QueuePatchOneOfCWProxy {
  const _$QueuePatchOneOfCWProxyImpl(this._value);

  final QueuePatchOneOf _value;

  @override
  QueuePatchOneOf current(int? current) => this(current: current);

  @override
  QueuePatchOneOf items(List<QueueItem> items) => this(items: items);

  @override
  QueuePatchOneOf op(QueuePatchOneOfOpEnum op) => this(op: op);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatchOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatchOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatchOneOf call({
    Object? current = const $CopyWithPlaceholder(),
    Object? items = const $CopyWithPlaceholder(),
    Object? op = const $CopyWithPlaceholder(),
  }) {
    return QueuePatchOneOf(
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as int?,
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<QueueItem>,
      op: op == const $CopyWithPlaceholder()
          ? _value.op
          // ignore: cast_nullable_to_non_nullable
          : op as QueuePatchOneOfOpEnum,
    );
  }
}

extension $QueuePatchOneOfCopyWith on QueuePatchOneOf {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatchOneOf.copyWith(...)` or like so:`instanceOfQueuePatchOneOf.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchOneOfCWProxy get copyWith => _$QueuePatchOneOfCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatchOneOf _$QueuePatchOneOfFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueuePatchOneOf', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['items', 'op']);
      final val = QueuePatchOneOf(
        current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
        items: $checkedConvert(
          'items',
          (v) => (v as List<dynamic>)
              .map((e) => QueueItem.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        op: $checkedConvert(
          'op',
          (v) => $enumDecode(_$QueuePatchOneOfOpEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueuePatchOneOfToJson(QueuePatchOneOf instance) =>
    <String, dynamic>{
      'current': ?instance.current,
      'items': instance.items.map((e) => e.toJson()).toList(),
      'op': _$QueuePatchOneOfOpEnumEnumMap[instance.op]!,
    };

const _$QueuePatchOneOfOpEnumEnumMap = {QueuePatchOneOfOpEnum.reset: 'reset'};
