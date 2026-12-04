// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'smart_field.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SmartFieldCWProxy {
  SmartField group(String group);

  SmartField label(String label);

  SmartField name(String name);

  SmartField valueType(String valueType);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartField(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartField(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartField call({String group, String label, String name, String valueType});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSmartField.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSmartField.copyWith.fieldName(...)`
class _$SmartFieldCWProxyImpl implements _$SmartFieldCWProxy {
  const _$SmartFieldCWProxyImpl(this._value);

  final SmartField _value;

  @override
  SmartField group(String group) => this(group: group);

  @override
  SmartField label(String label) => this(label: label);

  @override
  SmartField name(String name) => this(name: name);

  @override
  SmartField valueType(String valueType) => this(valueType: valueType);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartField(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartField(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartField call({
    Object? group = const $CopyWithPlaceholder(),
    Object? label = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? valueType = const $CopyWithPlaceholder(),
  }) {
    return SmartField(
      group: group == const $CopyWithPlaceholder()
          ? _value.group
          // ignore: cast_nullable_to_non_nullable
          : group as String,
      label: label == const $CopyWithPlaceholder()
          ? _value.label
          // ignore: cast_nullable_to_non_nullable
          : label as String,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      valueType: valueType == const $CopyWithPlaceholder()
          ? _value.valueType
          // ignore: cast_nullable_to_non_nullable
          : valueType as String,
    );
  }
}

extension $SmartFieldCopyWith on SmartField {
  /// Returns a callable class that can be used as follows: `instanceOfSmartField.copyWith(...)` or like so:`instanceOfSmartField.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SmartFieldCWProxy get copyWith => _$SmartFieldCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SmartField _$SmartFieldFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SmartField', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['group', 'label', 'name', 'valueType'],
      );
      final val = SmartField(
        group: $checkedConvert('group', (v) => v as String),
        label: $checkedConvert('label', (v) => v as String),
        name: $checkedConvert('name', (v) => v as String),
        valueType: $checkedConvert('valueType', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$SmartFieldToJson(SmartField instance) =>
    <String, dynamic>{
      'group': instance.group,
      'label': instance.label,
      'name': instance.name,
      'valueType': instance.valueType,
    };
