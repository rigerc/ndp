// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'load_status_one_of1.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LoadStatusOneOf1CWProxy {
  LoadStatusOneOf1 done(int done);

  LoadStatusOneOf1 phase(String phase);

  LoadStatusOneOf1 status(LoadStatusOneOf1StatusEnum status);

  LoadStatusOneOf1 total(int? total);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoadStatusOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoadStatusOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  LoadStatusOneOf1 call({
    int done,
    String phase,
    LoadStatusOneOf1StatusEnum status,
    int? total,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLoadStatusOneOf1.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLoadStatusOneOf1.copyWith.fieldName(...)`
class _$LoadStatusOneOf1CWProxyImpl implements _$LoadStatusOneOf1CWProxy {
  const _$LoadStatusOneOf1CWProxyImpl(this._value);

  final LoadStatusOneOf1 _value;

  @override
  LoadStatusOneOf1 done(int done) => this(done: done);

  @override
  LoadStatusOneOf1 phase(String phase) => this(phase: phase);

  @override
  LoadStatusOneOf1 status(LoadStatusOneOf1StatusEnum status) =>
      this(status: status);

  @override
  LoadStatusOneOf1 total(int? total) => this(total: total);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoadStatusOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoadStatusOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  LoadStatusOneOf1 call({
    Object? done = const $CopyWithPlaceholder(),
    Object? phase = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
  }) {
    return LoadStatusOneOf1(
      done: done == const $CopyWithPlaceholder()
          ? _value.done
          // ignore: cast_nullable_to_non_nullable
          : done as int,
      phase: phase == const $CopyWithPlaceholder()
          ? _value.phase
          // ignore: cast_nullable_to_non_nullable
          : phase as String,
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as LoadStatusOneOf1StatusEnum,
      total: total == const $CopyWithPlaceholder()
          ? _value.total
          // ignore: cast_nullable_to_non_nullable
          : total as int?,
    );
  }
}

extension $LoadStatusOneOf1CopyWith on LoadStatusOneOf1 {
  /// Returns a callable class that can be used as follows: `instanceOfLoadStatusOneOf1.copyWith(...)` or like so:`instanceOfLoadStatusOneOf1.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LoadStatusOneOf1CWProxy get copyWith => _$LoadStatusOneOf1CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LoadStatusOneOf1 _$LoadStatusOneOf1FromJson(Map<String, dynamic> json) =>
    $checkedCreate('LoadStatusOneOf1', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['done', 'phase', 'status']);
      final val = LoadStatusOneOf1(
        done: $checkedConvert('done', (v) => (v as num).toInt()),
        phase: $checkedConvert('phase', (v) => v as String),
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$LoadStatusOneOf1StatusEnumEnumMap, v),
        ),
        total: $checkedConvert('total', (v) => (v as num?)?.toInt()),
      );
      return val;
    });

Map<String, dynamic> _$LoadStatusOneOf1ToJson(LoadStatusOneOf1 instance) =>
    <String, dynamic>{
      'done': instance.done,
      'phase': instance.phase,
      'status': _$LoadStatusOneOf1StatusEnumEnumMap[instance.status]!,
      'total': ?instance.total,
    };

const _$LoadStatusOneOf1StatusEnumEnumMap = {
  LoadStatusOneOf1StatusEnum.loading: 'loading',
};
