// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'load_status_one_of.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LoadStatusOneOfCWProxy {
  LoadStatusOneOf status(LoadStatusOneOfStatusEnum status);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoadStatusOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoadStatusOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  LoadStatusOneOf call({LoadStatusOneOfStatusEnum status});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLoadStatusOneOf.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLoadStatusOneOf.copyWith.fieldName(...)`
class _$LoadStatusOneOfCWProxyImpl implements _$LoadStatusOneOfCWProxy {
  const _$LoadStatusOneOfCWProxyImpl(this._value);

  final LoadStatusOneOf _value;

  @override
  LoadStatusOneOf status(LoadStatusOneOfStatusEnum status) =>
      this(status: status);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoadStatusOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoadStatusOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  LoadStatusOneOf call({Object? status = const $CopyWithPlaceholder()}) {
    return LoadStatusOneOf(
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as LoadStatusOneOfStatusEnum,
    );
  }
}

extension $LoadStatusOneOfCopyWith on LoadStatusOneOf {
  /// Returns a callable class that can be used as follows: `instanceOfLoadStatusOneOf.copyWith(...)` or like so:`instanceOfLoadStatusOneOf.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LoadStatusOneOfCWProxy get copyWith => _$LoadStatusOneOfCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LoadStatusOneOf _$LoadStatusOneOfFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LoadStatusOneOf', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['status']);
      final val = LoadStatusOneOf(
        status: $checkedConvert(
          'status',
          (v) => $enumDecode(_$LoadStatusOneOfStatusEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LoadStatusOneOfToJson(LoadStatusOneOf instance) =>
    <String, dynamic>{
      'status': _$LoadStatusOneOfStatusEnumEnumMap[instance.status]!,
    };

const _$LoadStatusOneOfStatusEnumEnumMap = {
  LoadStatusOneOfStatusEnum.idle: 'idle',
};
