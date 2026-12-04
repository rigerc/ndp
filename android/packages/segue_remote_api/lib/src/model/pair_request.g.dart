// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pair_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PairRequestCWProxy {
  PairRequest code(String? code);

  PairRequest deviceName(String deviceName);

  PairRequest nonce(String? nonce);

  PairRequest proof(String? proof);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PairRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PairRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  PairRequest call({
    String? code,
    String deviceName,
    String? nonce,
    String? proof,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPairRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPairRequest.copyWith.fieldName(...)`
class _$PairRequestCWProxyImpl implements _$PairRequestCWProxy {
  const _$PairRequestCWProxyImpl(this._value);

  final PairRequest _value;

  @override
  PairRequest code(String? code) => this(code: code);

  @override
  PairRequest deviceName(String deviceName) => this(deviceName: deviceName);

  @override
  PairRequest nonce(String? nonce) => this(nonce: nonce);

  @override
  PairRequest proof(String? proof) => this(proof: proof);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PairRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PairRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  PairRequest call({
    Object? code = const $CopyWithPlaceholder(),
    Object? deviceName = const $CopyWithPlaceholder(),
    Object? nonce = const $CopyWithPlaceholder(),
    Object? proof = const $CopyWithPlaceholder(),
  }) {
    return PairRequest(
      code: code == const $CopyWithPlaceholder()
          ? _value.code
          // ignore: cast_nullable_to_non_nullable
          : code as String?,
      deviceName: deviceName == const $CopyWithPlaceholder()
          ? _value.deviceName
          // ignore: cast_nullable_to_non_nullable
          : deviceName as String,
      nonce: nonce == const $CopyWithPlaceholder()
          ? _value.nonce
          // ignore: cast_nullable_to_non_nullable
          : nonce as String?,
      proof: proof == const $CopyWithPlaceholder()
          ? _value.proof
          // ignore: cast_nullable_to_non_nullable
          : proof as String?,
    );
  }
}

extension $PairRequestCopyWith on PairRequest {
  /// Returns a callable class that can be used as follows: `instanceOfPairRequest.copyWith(...)` or like so:`instanceOfPairRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PairRequestCWProxy get copyWith => _$PairRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PairRequest _$PairRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PairRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['deviceName']);
      final val = PairRequest(
        code: $checkedConvert('code', (v) => v as String?),
        deviceName: $checkedConvert('deviceName', (v) => v as String),
        nonce: $checkedConvert('nonce', (v) => v as String?),
        proof: $checkedConvert('proof', (v) => v as String?),
      );
      return val;
    });

Map<String, dynamic> _$PairRequestToJson(PairRequest instance) =>
    <String, dynamic>{
      'code': ?instance.code,
      'deviceName': instance.deviceName,
      'nonce': ?instance.nonce,
      'proof': ?instance.proof,
    };
