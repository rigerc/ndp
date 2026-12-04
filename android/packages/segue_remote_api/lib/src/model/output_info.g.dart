// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'output_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$OutputInfoCWProxy {
  OutputInfo id(String id);

  OutputInfo isDefault(bool isDefault);

  OutputInfo name(String name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `OutputInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// OutputInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  OutputInfo call({String id, bool isDefault, String name});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfOutputInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfOutputInfo.copyWith.fieldName(...)`
class _$OutputInfoCWProxyImpl implements _$OutputInfoCWProxy {
  const _$OutputInfoCWProxyImpl(this._value);

  final OutputInfo _value;

  @override
  OutputInfo id(String id) => this(id: id);

  @override
  OutputInfo isDefault(bool isDefault) => this(isDefault: isDefault);

  @override
  OutputInfo name(String name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `OutputInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// OutputInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  OutputInfo call({
    Object? id = const $CopyWithPlaceholder(),
    Object? isDefault = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return OutputInfo(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      isDefault: isDefault == const $CopyWithPlaceholder()
          ? _value.isDefault
          // ignore: cast_nullable_to_non_nullable
          : isDefault as bool,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
    );
  }
}

extension $OutputInfoCopyWith on OutputInfo {
  /// Returns a callable class that can be used as follows: `instanceOfOutputInfo.copyWith(...)` or like so:`instanceOfOutputInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$OutputInfoCWProxy get copyWith => _$OutputInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OutputInfo _$OutputInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('OutputInfo', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'isDefault', 'name']);
      final val = OutputInfo(
        id: $checkedConvert('id', (v) => v as String),
        isDefault: $checkedConvert('isDefault', (v) => v as bool),
        name: $checkedConvert('name', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$OutputInfoToJson(OutputInfo instance) =>
    <String, dynamic>{
      'id': instance.id,
      'isDefault': instance.isDefault,
      'name': instance.name,
    };
