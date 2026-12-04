// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'smart_catalog.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SmartCatalogCWProxy {
  SmartCatalog fields(List<SmartField> fields);

  SmartCatalog operators(Map<String, List<String>> operators);

  SmartCatalog templates(List<SmartTemplate> templates);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartCatalog(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartCatalog(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartCatalog call({
    List<SmartField> fields,
    Map<String, List<String>> operators,
    List<SmartTemplate> templates,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSmartCatalog.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSmartCatalog.copyWith.fieldName(...)`
class _$SmartCatalogCWProxyImpl implements _$SmartCatalogCWProxy {
  const _$SmartCatalogCWProxyImpl(this._value);

  final SmartCatalog _value;

  @override
  SmartCatalog fields(List<SmartField> fields) => this(fields: fields);

  @override
  SmartCatalog operators(Map<String, List<String>> operators) =>
      this(operators: operators);

  @override
  SmartCatalog templates(List<SmartTemplate> templates) =>
      this(templates: templates);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartCatalog(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartCatalog(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartCatalog call({
    Object? fields = const $CopyWithPlaceholder(),
    Object? operators = const $CopyWithPlaceholder(),
    Object? templates = const $CopyWithPlaceholder(),
  }) {
    return SmartCatalog(
      fields: fields == const $CopyWithPlaceholder()
          ? _value.fields
          // ignore: cast_nullable_to_non_nullable
          : fields as List<SmartField>,
      operators: operators == const $CopyWithPlaceholder()
          ? _value.operators
          // ignore: cast_nullable_to_non_nullable
          : operators as Map<String, List<String>>,
      templates: templates == const $CopyWithPlaceholder()
          ? _value.templates
          // ignore: cast_nullable_to_non_nullable
          : templates as List<SmartTemplate>,
    );
  }
}

extension $SmartCatalogCopyWith on SmartCatalog {
  /// Returns a callable class that can be used as follows: `instanceOfSmartCatalog.copyWith(...)` or like so:`instanceOfSmartCatalog.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SmartCatalogCWProxy get copyWith => _$SmartCatalogCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SmartCatalog _$SmartCatalogFromJson(
  Map<String, dynamic> json,
) => $checkedCreate('SmartCatalog', json, ($checkedConvert) {
  $checkKeys(json, requiredKeys: const ['fields', 'operators', 'templates']);
  final val = SmartCatalog(
    fields: $checkedConvert(
      'fields',
      (v) => (v as List<dynamic>)
          .map((e) => SmartField.fromJson(e as Map<String, dynamic>))
          .toList(),
    ),
    operators: $checkedConvert(
      'operators',
      (v) => (v as Map<String, dynamic>).map(
        (k, e) =>
            MapEntry(k, (e as List<dynamic>).map((e) => e as String).toList()),
      ),
    ),
    templates: $checkedConvert(
      'templates',
      (v) => (v as List<dynamic>)
          .map((e) => SmartTemplate.fromJson(e as Map<String, dynamic>))
          .toList(),
    ),
  );
  return val;
});

Map<String, dynamic> _$SmartCatalogToJson(SmartCatalog instance) =>
    <String, dynamic>{
      'fields': instance.fields.map((e) => e.toJson()).toList(),
      'operators': instance.operators,
      'templates': instance.templates.map((e) => e.toJson()).toList(),
    };
