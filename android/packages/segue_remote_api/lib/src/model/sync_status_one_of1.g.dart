// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'sync_status_one_of1.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SyncStatusOneOf1CWProxy {
  SyncStatusOneOf1 done(int done);

  SyncStatusOneOf1 mode(String mode);

  SyncStatusOneOf1 phase(String phase);

  SyncStatusOneOf1 status(SyncStatusOneOf1StatusEnum status);

  SyncStatusOneOf1 total(int? total);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SyncStatusOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SyncStatusOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  SyncStatusOneOf1 call({
    int done,
    String mode,
    String phase,
    SyncStatusOneOf1StatusEnum status,
    int? total,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSyncStatusOneOf1.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSyncStatusOneOf1.copyWith.fieldName(...)`
class _$SyncStatusOneOf1CWProxyImpl implements _$SyncStatusOneOf1CWProxy {
  const _$SyncStatusOneOf1CWProxyImpl(this._value);

  final SyncStatusOneOf1 _value;

  @override
  SyncStatusOneOf1 done(int done) => this(done: done);

  @override
  SyncStatusOneOf1 mode(String mode) => this(mode: mode);

  @override
  SyncStatusOneOf1 phase(String phase) => this(phase: phase);

  @override
  SyncStatusOneOf1 status(SyncStatusOneOf1StatusEnum status) =>
      this(status: status);

  @override
  SyncStatusOneOf1 total(int? total) => this(total: total);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SyncStatusOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SyncStatusOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  SyncStatusOneOf1 call({
    Object? done = const $CopyWithPlaceholder(),
    Object? mode = const $CopyWithPlaceholder(),
    Object? phase = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
  }) {
    return SyncStatusOneOf1(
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
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as SyncStatusOneOf1StatusEnum,
      total: total == const $CopyWithPlaceholder()
          ? _value.total
          // ignore: cast_nullable_to_non_nullable
          : total as int?,
    );
  }
}

extension $SyncStatusOneOf1CopyWith on SyncStatusOneOf1 {
  /// Returns a callable class that can be used as follows: `instanceOfSyncStatusOneOf1.copyWith(...)` or like so:`instanceOfSyncStatusOneOf1.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SyncStatusOneOf1CWProxy get copyWith => _$SyncStatusOneOf1CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SyncStatusOneOf1 _$SyncStatusOneOf1FromJson(Map<String, dynamic> json) =>
    $checkedCreate('SyncStatusOneOf1', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['done', 'mode', 'phase', 'status']);
      final val = SyncStatusOneOf1(
        done: $checkedConvert('done', (v) => (v as num).toInt()),
        mode: $checkedConvert('mode', (v) => v as String),
        phase: $checkedConvert('phase', (v) => v as String),
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$SyncStatusOneOf1StatusEnumEnumMap, v),
        ),
        total: $checkedConvert('total', (v) => (v as num?)?.toInt()),
      );
      return val;
    });

Map<String, dynamic> _$SyncStatusOneOf1ToJson(SyncStatusOneOf1 instance) =>
    <String, dynamic>{
      'done': instance.done,
      'mode': instance.mode,
      'phase': instance.phase,
      'status': _$SyncStatusOneOf1StatusEnumEnumMap[instance.status]!,
      'total': ?instance.total,
    };

const _$SyncStatusOneOf1StatusEnumEnumMap = {
  SyncStatusOneOf1StatusEnum.syncing: 'syncing',
};
