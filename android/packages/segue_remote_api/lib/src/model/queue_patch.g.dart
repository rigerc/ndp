// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_patch.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueuePatchCWProxy {
  QueuePatch current(int? current);

  QueuePatch items(List<QueueItem> items);

  QueuePatch op(QueuePatchOpEnum op);

  QueuePatch index(int index);

  QueuePatch from(int from);

  QueuePatch to(int to);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatch(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatch(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatch call({
    int? current,
    List<QueueItem> items,
    QueuePatchOpEnum op,
    int index,
    int from,
    int to,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueuePatch.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueuePatch.copyWith.fieldName(...)`
class _$QueuePatchCWProxyImpl implements _$QueuePatchCWProxy {
  const _$QueuePatchCWProxyImpl(this._value);

  final QueuePatch _value;

  @override
  QueuePatch current(int? current) => this(current: current);

  @override
  QueuePatch items(List<QueueItem> items) => this(items: items);

  @override
  QueuePatch op(QueuePatchOpEnum op) => this(op: op);

  @override
  QueuePatch index(int index) => this(index: index);

  @override
  QueuePatch from(int from) => this(from: from);

  @override
  QueuePatch to(int to) => this(to: to);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueuePatch(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueuePatch(...).copyWith(id: 12, name: "My name")
  /// ````
  QueuePatch call({
    Object? current = const $CopyWithPlaceholder(),
    Object? items = const $CopyWithPlaceholder(),
    Object? op = const $CopyWithPlaceholder(),
    Object? index = const $CopyWithPlaceholder(),
    Object? from = const $CopyWithPlaceholder(),
    Object? to = const $CopyWithPlaceholder(),
  }) {
    return QueuePatch(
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
          : op as QueuePatchOpEnum,
      index: index == const $CopyWithPlaceholder()
          ? _value.index
          // ignore: cast_nullable_to_non_nullable
          : index as int,
      from: from == const $CopyWithPlaceholder()
          ? _value.from
          // ignore: cast_nullable_to_non_nullable
          : from as int,
      to: to == const $CopyWithPlaceholder()
          ? _value.to
          // ignore: cast_nullable_to_non_nullable
          : to as int,
    );
  }
}

extension $QueuePatchCopyWith on QueuePatch {
  /// Returns a callable class that can be used as follows: `instanceOfQueuePatch.copyWith(...)` or like so:`instanceOfQueuePatch.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueuePatchCWProxy get copyWith => _$QueuePatchCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueuePatch _$QueuePatchFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('QueuePatch', json, ($checkedConvert) {
  $checkKeys(json, requiredKeys: const ['items', 'op', 'index', 'from', 'to']);
  final val = QueuePatch(
    current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
    items: $checkedConvert(
      'items',
      (v) => (v as List<dynamic>)
          .map((e) => QueueItem.fromJson(e as Map<String, dynamic>))
          .toList(),
    ),
    op: $checkedConvert('op', (v) => $enumDecode(_$QueuePatchOpEnumEnumMap, v)),
    index: $checkedConvert('index', (v) => (v as num).toInt()),
    from: $checkedConvert('from', (v) => (v as num).toInt()),
    to: $checkedConvert('to', (v) => (v as num).toInt()),
  );
  return val;
});

Map<String, dynamic> _$QueuePatchToJson(QueuePatch instance) =>
    <String, dynamic>{
      'current': ?instance.current,
      'items': instance.items.map((e) => e.toJson()).toList(),
      'op': _$QueuePatchOpEnumEnumMap[instance.op]!,
      'index': instance.index,
      'from': instance.from,
      'to': instance.to,
    };

const _$QueuePatchOpEnumEnumMap = {QueuePatchOpEnum.meta: 'meta'};
