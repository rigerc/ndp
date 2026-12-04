// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'love_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LoveRequestCWProxy {
  LoveRequest loved(bool loved);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoveRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoveRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  LoveRequest call({bool loved});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLoveRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLoveRequest.copyWith.fieldName(...)`
class _$LoveRequestCWProxyImpl implements _$LoveRequestCWProxy {
  const _$LoveRequestCWProxyImpl(this._value);

  final LoveRequest _value;

  @override
  LoveRequest loved(bool loved) => this(loved: loved);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LoveRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LoveRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  LoveRequest call({Object? loved = const $CopyWithPlaceholder()}) {
    return LoveRequest(
      loved: loved == const $CopyWithPlaceholder()
          ? _value.loved
          // ignore: cast_nullable_to_non_nullable
          : loved as bool,
    );
  }
}

extension $LoveRequestCopyWith on LoveRequest {
  /// Returns a callable class that can be used as follows: `instanceOfLoveRequest.copyWith(...)` or like so:`instanceOfLoveRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LoveRequestCWProxy get copyWith => _$LoveRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LoveRequest _$LoveRequestFromJson(Map<String, dynamic> json) => $checkedCreate(
  'LoveRequest',
  json,
  ($checkedConvert) {
    $checkKeys(json, requiredKeys: const ['loved']);
    final val = LoveRequest(loved: $checkedConvert('loved', (v) => v as bool));
    return val;
  },
);

Map<String, dynamic> _$LoveRequestToJson(LoveRequest instance) =>
    <String, dynamic>{'loved': instance.loved};
