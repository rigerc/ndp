// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'load_status.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LoadStatusCWProxy {
  LoadStatus status(LoadStatusStatusEnum status);

  LoadStatus done(int done);

  LoadStatus phase(String phase);

  LoadStatus total(int? total);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoadStatus(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoadStatus(...).copyWith(id: 12, name: "My name")
  /// ````
  LoadStatus call({
    LoadStatusStatusEnum status,
    int done,
    String phase,
    int? total,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLoadStatus.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLoadStatus.copyWith.fieldName(...)`
class _$LoadStatusCWProxyImpl implements _$LoadStatusCWProxy {
  const _$LoadStatusCWProxyImpl(this._value);

  final LoadStatus _value;

  @override
  LoadStatus status(LoadStatusStatusEnum status) => this(status: status);

  @override
  LoadStatus done(int done) => this(done: done);

  @override
  LoadStatus phase(String phase) => this(phase: phase);

  @override
  LoadStatus total(int? total) => this(total: total);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoadStatus(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoadStatus(...).copyWith(id: 12, name: "My name")
  /// ````
  LoadStatus call({
    Object? status = const $CopyWithPlaceholder(),
    Object? done = const $CopyWithPlaceholder(),
    Object? phase = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
  }) {
    return LoadStatus(
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as LoadStatusStatusEnum,
      done: done == const $CopyWithPlaceholder()
          ? _value.done
          // ignore: cast_nullable_to_non_nullable
          : done as int,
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

extension $LoadStatusCopyWith on LoadStatus {
  /// Returns a callable class that can be used as follows: `instanceOfLoadStatus.copyWith(...)` or like so:`instanceOfLoadStatus.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LoadStatusCWProxy get copyWith => _$LoadStatusCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LoadStatus _$LoadStatusFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LoadStatus', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['status', 'done', 'phase']);
      final val = LoadStatus(
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$LoadStatusStatusEnumEnumMap, v),
        ),
        done: $checkedConvert('done', (v) => (v as num).toInt()),
        phase: $checkedConvert('phase', (v) => v as String),
        total: $checkedConvert('total', (v) => (v as num?)?.toInt()),
      );
      return val;
    });

Map<String, dynamic> _$LoadStatusToJson(LoadStatus instance) =>
    <String, dynamic>{
      'status': _$LoadStatusStatusEnumEnumMap[instance.status]!,
      'done': instance.done,
      'phase': instance.phase,
      'total': ?instance.total,
    };

const _$LoadStatusStatusEnumEnumMap = {LoadStatusStatusEnum.loading: 'loading'};
