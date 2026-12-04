// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'volume_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$VolumeRequestCWProxy {
  VolumeRequest volume(int volume);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `VolumeRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// VolumeRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  VolumeRequest call({int volume});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfVolumeRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfVolumeRequest.copyWith.fieldName(...)`
class _$VolumeRequestCWProxyImpl implements _$VolumeRequestCWProxy {
  const _$VolumeRequestCWProxyImpl(this._value);

  final VolumeRequest _value;

  @override
  VolumeRequest volume(int volume) => this(volume: volume);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `VolumeRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// VolumeRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  VolumeRequest call({Object? volume = const $CopyWithPlaceholder()}) {
    return VolumeRequest(
      volume: volume == const $CopyWithPlaceholder()
          ? _value.volume
          // ignore: cast_nullable_to_non_nullable
          : volume as int,
    );
  }
}

extension $VolumeRequestCopyWith on VolumeRequest {
  /// Returns a callable class that can be used as follows: `instanceOfVolumeRequest.copyWith(...)` or like so:`instanceOfVolumeRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$VolumeRequestCWProxy get copyWith => _$VolumeRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

VolumeRequest _$VolumeRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('VolumeRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['volume']);
      final val = VolumeRequest(
        volume: $checkedConvert('volume', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$VolumeRequestToJson(VolumeRequest instance) =>
    <String, dynamic>{'volume': instance.volume};
