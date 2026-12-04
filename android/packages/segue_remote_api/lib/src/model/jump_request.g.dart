// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'jump_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$JumpRequestCWProxy {
  JumpRequest index(int index);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `JumpRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// JumpRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  JumpRequest call({int index});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfJumpRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfJumpRequest.copyWith.fieldName(...)`
class _$JumpRequestCWProxyImpl implements _$JumpRequestCWProxy {
  const _$JumpRequestCWProxyImpl(this._value);

  final JumpRequest _value;

  @override
  JumpRequest index(int index) => this(index: index);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `JumpRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// JumpRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  JumpRequest call({Object? index = const $CopyWithPlaceholder()}) {
    return JumpRequest(
      index: index == const $CopyWithPlaceholder()
          ? _value.index
          // ignore: cast_nullable_to_non_nullable
          : index as int,
    );
  }
}

extension $JumpRequestCopyWith on JumpRequest {
  /// Returns a callable class that can be used as follows: `instanceOfJumpRequest.copyWith(...)` or like so:`instanceOfJumpRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$JumpRequestCWProxy get copyWith => _$JumpRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

JumpRequest _$JumpRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('JumpRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['index']);
      final val = JumpRequest(
        index: $checkedConvert('index', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$JumpRequestToJson(JumpRequest instance) =>
    <String, dynamic>{'index': instance.index};
