// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'sync_status_one_of.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SyncStatusOneOfCWProxy {
  SyncStatusOneOf status(SyncStatusOneOfStatusEnum status);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SyncStatusOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SyncStatusOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  SyncStatusOneOf call({SyncStatusOneOfStatusEnum status});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSyncStatusOneOf.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSyncStatusOneOf.copyWith.fieldName(...)`
class _$SyncStatusOneOfCWProxyImpl implements _$SyncStatusOneOfCWProxy {
  const _$SyncStatusOneOfCWProxyImpl(this._value);

  final SyncStatusOneOf _value;

  @override
  SyncStatusOneOf status(SyncStatusOneOfStatusEnum status) =>
      this(status: status);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SyncStatusOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SyncStatusOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  SyncStatusOneOf call({Object? status = const $CopyWithPlaceholder()}) {
    return SyncStatusOneOf(
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as SyncStatusOneOfStatusEnum,
    );
  }
}

extension $SyncStatusOneOfCopyWith on SyncStatusOneOf {
  /// Returns a callable class that can be used as follows: `instanceOfSyncStatusOneOf.copyWith(...)` or like so:`instanceOfSyncStatusOneOf.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SyncStatusOneOfCWProxy get copyWith => _$SyncStatusOneOfCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SyncStatusOneOf _$SyncStatusOneOfFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SyncStatusOneOf', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['status']);
      final val = SyncStatusOneOf(
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$SyncStatusOneOfStatusEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$SyncStatusOneOfToJson(SyncStatusOneOf instance) =>
    <String, dynamic>{
      'status': _$SyncStatusOneOfStatusEnumEnumMap[instance.status]!,
    };

const _$SyncStatusOneOfStatusEnumEnumMap = {
  SyncStatusOneOfStatusEnum.idle: 'idle',
};
