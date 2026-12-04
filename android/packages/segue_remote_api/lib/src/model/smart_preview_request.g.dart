// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'smart_preview_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SmartPreviewRequestCWProxy {
  SmartPreviewRequest criteria(Object criteria);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartPreviewRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartPreviewRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartPreviewRequest call({Object criteria});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSmartPreviewRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSmartPreviewRequest.copyWith.fieldName(...)`
class _$SmartPreviewRequestCWProxyImpl implements _$SmartPreviewRequestCWProxy {
  const _$SmartPreviewRequestCWProxyImpl(this._value);

  final SmartPreviewRequest _value;

  @override
  SmartPreviewRequest criteria(Object criteria) => this(criteria: criteria);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SmartPreviewRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SmartPreviewRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  SmartPreviewRequest call({Object? criteria = const $CopyWithPlaceholder()}) {
    return SmartPreviewRequest(
      criteria: criteria == const $CopyWithPlaceholder()
          ? _value.criteria
          // ignore: cast_nullable_to_non_nullable
          : criteria as Object,
    );
  }
}

extension $SmartPreviewRequestCopyWith on SmartPreviewRequest {
  /// Returns a callable class that can be used as follows: `instanceOfSmartPreviewRequest.copyWith(...)` or like so:`instanceOfSmartPreviewRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SmartPreviewRequestCWProxy get copyWith =>
      _$SmartPreviewRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SmartPreviewRequest _$SmartPreviewRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SmartPreviewRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['criteria']);
      final val = SmartPreviewRequest(
        criteria: $checkedConvert('criteria', (v) => v as Object),
      );
      return val;
    });

Map<String, dynamic> _$SmartPreviewRequestToJson(
  SmartPreviewRequest instance,
) => <String, dynamic>{'criteria': instance.criteria};
