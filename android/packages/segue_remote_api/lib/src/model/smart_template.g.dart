// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'smart_template.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SmartTemplateCWProxy {
  SmartTemplate criteria(Object criteria);

  SmartTemplate id(String id);

  SmartTemplate name(String name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartTemplate(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartTemplate(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartTemplate call({Object criteria, String id, String name});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSmartTemplate.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSmartTemplate.copyWith.fieldName(...)`
class _$SmartTemplateCWProxyImpl implements _$SmartTemplateCWProxy {
  const _$SmartTemplateCWProxyImpl(this._value);

  final SmartTemplate _value;

  @override
  SmartTemplate criteria(Object criteria) => this(criteria: criteria);

  @override
  SmartTemplate id(String id) => this(id: id);

  @override
  SmartTemplate name(String name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartTemplate(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartTemplate(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartTemplate call({
    Object? criteria = const $CopyWithPlaceholder(),
    Object? id = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return SmartTemplate(
      criteria: criteria == const $CopyWithPlaceholder()
          ? _value.criteria
          // ignore: cast_nullable_to_non_nullable
          : criteria as Object,
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
    );
  }
}

extension $SmartTemplateCopyWith on SmartTemplate {
  /// Returns a callable class that can be used as follows: `instanceOfSmartTemplate.copyWith(...)` or like so:`instanceOfSmartTemplate.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SmartTemplateCWProxy get copyWith => _$SmartTemplateCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SmartTemplate _$SmartTemplateFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SmartTemplate', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['criteria', 'id', 'name']);
      final val = SmartTemplate(
        criteria: $checkedConvert('criteria', (v) => v as Object),
        id: $checkedConvert('id', (v) => v as String),
        name: $checkedConvert('name', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$SmartTemplateToJson(SmartTemplate instance) =>
    <String, dynamic>{
      'criteria': instance.criteria,
      'id': instance.id,
      'name': instance.name,
    };
