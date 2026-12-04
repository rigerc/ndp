// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pair_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PairResponseCWProxy {
  PairResponse desktop(DesktopInfo desktop);

  PairResponse deviceId(String deviceId);

  PairResponse scopes(List<String> scopes);

  PairResponse token(String token);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PairResponse(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PairResponse(...).copyWith(id: 12, name: "My name")
  /// ````
  PairResponse call({
    DesktopInfo desktop,
    String deviceId,
    List<String> scopes,
    String token,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPairResponse.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPairResponse.copyWith.fieldName(...)`
class _$PairResponseCWProxyImpl implements _$PairResponseCWProxy {
  const _$PairResponseCWProxyImpl(this._value);

  final PairResponse _value;

  @override
  PairResponse desktop(DesktopInfo desktop) => this(desktop: desktop);

  @override
  PairResponse deviceId(String deviceId) => this(deviceId: deviceId);

  @override
  PairResponse scopes(List<String> scopes) => this(scopes: scopes);

  @override
  PairResponse token(String token) => this(token: token);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PairResponse(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PairResponse(...).copyWith(id: 12, name: "My name")
  /// ````
  PairResponse call({
    Object? desktop = const $CopyWithPlaceholder(),
    Object? deviceId = const $CopyWithPlaceholder(),
    Object? scopes = const $CopyWithPlaceholder(),
    Object? token = const $CopyWithPlaceholder(),
  }) {
    return PairResponse(
      desktop: desktop == const $CopyWithPlaceholder()
          ? _value.desktop
          // ignore: cast_nullable_to_non_nullable
          : desktop as DesktopInfo,
      deviceId: deviceId == const $CopyWithPlaceholder()
          ? _value.deviceId
          // ignore: cast_nullable_to_non_nullable
          : deviceId as String,
      scopes: scopes == const $CopyWithPlaceholder()
          ? _value.scopes
          // ignore: cast_nullable_to_non_nullable
          : scopes as List<String>,
      token: token == const $CopyWithPlaceholder()
          ? _value.token
          // ignore: cast_nullable_to_non_nullable
          : token as String,
    );
  }
}

extension $PairResponseCopyWith on PairResponse {
  /// Returns a callable class that can be used as follows: `instanceOfPairResponse.copyWith(...)` or like so:`instanceOfPairResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PairResponseCWProxy get copyWith => _$PairResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PairResponse _$PairResponseFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PairResponse', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const ['desktop', 'deviceId', 'scopes', 'token'],
      );
      final val = PairResponse(
        desktop: $checkedConvert(
          'desktop',
          (v) => DesktopInfo.fromJson(v as Map<String, dynamic>),
        ),
        deviceId: $checkedConvert('deviceId', (v) => v as String),
        scopes: $checkedConvert(
          'scopes',
          (v) => (v as List<dynamic>).map((e) => e as String).toList(),
        ),
        token: $checkedConvert('token', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$PairResponseToJson(PairResponse instance) =>
    <String, dynamic>{
      'desktop': instance.desktop.toJson(),
      'deviceId': instance.deviceId,
      'scopes': instance.scopes,
      'token': instance.token,
    };
