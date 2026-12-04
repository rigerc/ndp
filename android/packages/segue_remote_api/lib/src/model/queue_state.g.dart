// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_state.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueStateCWProxy {
  QueueState current(int? current);

  QueueState items(List<QueueItem> items);

  QueueState restorableQueue(RestorableQueue? restorableQueue);

  QueueState source_(QueueSourceInfo? source_);

  QueueState version(int version);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueState(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueState(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueState call({
    int? current,
    List<QueueItem> items,
    RestorableQueue? restorableQueue,
    QueueSourceInfo? source_,
    int version,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueState.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueState.copyWith.fieldName(...)`
class _$QueueStateCWProxyImpl implements _$QueueStateCWProxy {
  const _$QueueStateCWProxyImpl(this._value);

  final QueueState _value;

  @override
  QueueState current(int? current) => this(current: current);

  @override
  QueueState items(List<QueueItem> items) => this(items: items);

  @override
  QueueState restorableQueue(RestorableQueue? restorableQueue) =>
      this(restorableQueue: restorableQueue);

  @override
  QueueState source_(QueueSourceInfo? source_) => this(source_: source_);

  @override
  QueueState version(int version) => this(version: version);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueState(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueState(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueState call({
    Object? current = const $CopyWithPlaceholder(),
    Object? items = const $CopyWithPlaceholder(),
    Object? restorableQueue = const $CopyWithPlaceholder(),
    Object? source_ = const $CopyWithPlaceholder(),
    Object? version = const $CopyWithPlaceholder(),
  }) {
    return QueueState(
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as int?,
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<QueueItem>,
      restorableQueue: restorableQueue == const $CopyWithPlaceholder()
          ? _value.restorableQueue
          // ignore: cast_nullable_to_non_nullable
          : restorableQueue as RestorableQueue?,
      source_: source_ == const $CopyWithPlaceholder()
          ? _value.source_
          // ignore: cast_nullable_to_non_nullable
          : source_ as QueueSourceInfo?,
      version: version == const $CopyWithPlaceholder()
          ? _value.version
          // ignore: cast_nullable_to_non_nullable
          : version as int,
    );
  }
}

extension $QueueStateCopyWith on QueueState {
  /// Returns a callable class that can be used as follows: `instanceOfQueueState.copyWith(...)` or like so:`instanceOfQueueState.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueStateCWProxy get copyWith => _$QueueStateCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueState _$QueueStateFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueState', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['items', 'version']);
      final val = QueueState(
        current: $checkedConvert('current', (v) => (v as num?)?.toInt()),
        items: $checkedConvert(
          'items',
          (v) => (v as List<dynamic>)
              .map((e) => QueueItem.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        restorableQueue: $checkedConvert(
          'restorableQueue',
          (v) => v == null
              ? null
              : RestorableQueue.fromJson(v as Map<String, dynamic>),
        ),
        source_: $checkedConvert(
          'source',
          (v) => v == null
              ? null
              : QueueSourceInfo.fromJson(v as Map<String, dynamic>),
        ),
        version: $checkedConvert('version', (v) => (v as num).toInt()),
      );
      return val;
    }, fieldKeyMap: const {'source_': 'source'});

Map<String, dynamic> _$QueueStateToJson(QueueState instance) =>
    <String, dynamic>{
      'current': ?instance.current,
      'items': instance.items.map((e) => e.toJson()).toList(),
      'restorableQueue': ?instance.restorableQueue?.toJson(),
      'source': ?instance.source_?.toJson(),
      'version': instance.version,
    };
