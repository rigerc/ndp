// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'restorable_queue.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$RestorableQueueCWProxy {
  RestorableQueue changedBy(String? changedBy);

  RestorableQueue current(int? current);

  RestorableQueue items(List<QueueItem> items);

  RestorableQueue positionMs(int positionMs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `RestorableQueue(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// RestorableQueue(...).copyWith(id: 12, name: "My name")
  /// ````
  RestorableQueue call({
    String? changedBy,
    int? current,
    List<QueueItem> items,
    int positionMs,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfRestorableQueue.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfRestorableQueue.copyWith.fieldName(...)`
class _$RestorableQueueCWProxyImpl implements _$RestorableQueueCWProxy {
  const _$RestorableQueueCWProxyImpl(this._value);

  final RestorableQueue _value;

  @override
  RestorableQueue changedBy(String? changedBy) => this(changedBy: changedBy);

  @override
  RestorableQueue current(int? current) => this(current: current);

  @override
  RestorableQueue items(List<QueueItem> items) => this(items: items);

  @override
  RestorableQueue positionMs(int positionMs) => this(positionMs: positionMs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `RestorableQueue(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// RestorableQueue(...).copyWith(id: 12, name: "My name")
  /// ````
  RestorableQueue call({
    Object? changedBy = const $CopyWithPlaceholder(),
    Object? current = const $CopyWithPlaceholder(),
    Object? items = const $CopyWithPlaceholder(),
    Object? positionMs = const $CopyWithPlaceholder(),
  }) {
    return RestorableQueue(
      changedBy: changedBy == const $CopyWithPlaceholder()
          ? _value.changedBy
          // ignore: cast_nullable_to_non_nullable
          : changedBy as String?,
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as int?,
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<QueueItem>,
      positionMs: positionMs == const $CopyWithPlaceholder()
          ? _value.positionMs
          // ignore: cast_nullable_to_non_nullable
          : positionMs as int,
    );
  }
}

extension $RestorableQueueCopyWith on RestorableQueue {
  /// Returns a callable class that can be used as follows: `instanceOfRestorableQueue.copyWith(...)` or like so:`instanceOfRestorableQueue.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$RestorableQueueCWProxy get copyWith => _$RestorableQueueCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RestorableQueue _$RestorableQueueFromJson(Map<String, dynamic> json) =>
    $checkedCreate('RestorableQueue', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['items', 'positionMs']);
      final val = RestorableQueue(
        changedBy: $checkedConvert('changedBy', (v) => v as String?),
        current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
        items: $checkedConvert(
          'items',
          (v) => (v as List<dynamic>)
              .map((e) => QueueItem.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        positionMs: $checkedConvert('positionMs', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$RestorableQueueToJson(RestorableQueue instance) =>
    <String, dynamic>{
      'changedBy': ?instance.changedBy,
      'current': ?instance.current,
      'items': instance.items.map((e) => e.toJson()).toList(),
      'positionMs': instance.positionMs,
    };
