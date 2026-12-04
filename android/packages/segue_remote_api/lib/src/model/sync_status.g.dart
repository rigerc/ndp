// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'sync_status.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SyncStatusCWProxy {
  SyncStatus status(SyncStatusStatusEnum status);

  SyncStatus done(int done);

  SyncStatus mode(String mode);

  SyncStatus phase(String phase);

  SyncStatus total(int? total);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SyncStatus(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SyncStatus(...).copyWith(id: 12, name: "My name")
  /// ````
  SyncStatus call({
    SyncStatusStatusEnum status,
    int done,
    String mode,
    String phase,
    int? total,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSyncStatus.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSyncStatus.copyWith.fieldName(...)`
class _$SyncStatusCWProxyImpl implements _$SyncStatusCWProxy {
  const _$SyncStatusCWProxyImpl(this._value);

  final SyncStatus _value;

  @override
  SyncStatus status(SyncStatusStatusEnum status) => this(status: status);

  @override
  SyncStatus done(int done) => this(done: done);

  @override
  SyncStatus mode(String mode) => this(mode: mode);

  @override
  SyncStatus phase(String phase) => this(phase: phase);

  @override
  SyncStatus total(int? total) => this(total: total);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SyncStatus(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SyncStatus(...).copyWith(id: 12, name: "My name")
  /// ````
  SyncStatus call({
    Object? status = const $CopyWithPlaceholder(),
    Object? done = const $CopyWithPlaceholder(),
    Object? mode = const $CopyWithPlaceholder(),
    Object? phase = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
  }) {
    return SyncStatus(
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as SyncStatusStatusEnum,
      done: done == const $CopyWithPlaceholder()
          ? _value.done
          // ignore: cast_nullable_to_non_nullable
          : done as int,
      mode: mode == const $CopyWithPlaceholder()
          ? _value.mode
          // ignore: cast_nullable_to_non_nullable
          : mode as String,
      phase: phase == const $CopyWithPlaceholder()
          ? _value.phase
          // ignore: cast_nullable_to_non_nullable
          : phase as String,
      total: total == const $CopyWithPlaceholder()
          ? _value.total
          // ignore: cast_nullable_to_non_nullable
          : total as int?,
    );
  }
}

extension $SyncStatusCopyWith on SyncStatus {
  /// Returns a callable class that can be used as follows: `instanceOfSyncStatus.copyWith(...)` or like so:`instanceOfSyncStatus.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SyncStatusCWProxy get copyWith => _$SyncStatusCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SyncStatus _$SyncStatusFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SyncStatus', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['status', 'done', 'mode', 'phase']);
      final val = SyncStatus(
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$SyncStatusStatusEnumEnumMap, v),
        ),
        done: $checkedConvert('done', (v) => (v as num).toInt()),
        mode: $checkedConvert('mode', (v) => v as String),
        phase: $checkedConvert('phase', (v) => v as String),
        total: $checkedConvert('total', (v) => (v as num?)?.toInt()),
      );
      return val;
    });

Map<String, dynamic> _$SyncStatusToJson(SyncStatus instance) =>
    <String, dynamic>{
      'status': _$SyncStatusStatusEnumEnumMap[instance.status]!,
      'done': instance.done,
      'mode': instance.mode,
      'phase': instance.phase,
      'total': ?instance.total,
    };

const _$SyncStatusStatusEnumEnumMap = {SyncStatusStatusEnum.syncing: 'syncing'};
