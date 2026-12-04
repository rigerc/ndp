// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'outputs_response.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$OutputsResponseCWProxy {
  OutputsResponse current(CurrentOutput current);

  OutputsResponse devices(List<OutputInfo> devices);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `OutputsResponse(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// OutputsResponse(...).copyWith(id: 12, name: "My name")
  /// ````
  OutputsResponse call({CurrentOutput current, List<OutputInfo> devices});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfOutputsResponse.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfOutputsResponse.copyWith.fieldName(...)`
class _$OutputsResponseCWProxyImpl implements _$OutputsResponseCWProxy {
  const _$OutputsResponseCWProxyImpl(this._value);

  final OutputsResponse _value;

  @override
  OutputsResponse current(CurrentOutput current) => this(current: current);

  @override
  OutputsResponse devices(List<OutputInfo> devices) => this(devices: devices);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `OutputsResponse(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// OutputsResponse(...).copyWith(id: 12, name: "My name")
  /// ````
  OutputsResponse call({
    Object? current = const $CopyWithPlaceholder(),
    Object? devices = const $CopyWithPlaceholder(),
  }) {
    return OutputsResponse(
      current: current == const $CopyWithPlaceholder()
          ? _value.current
          // ignore: cast_nullable_to_non_nullable
          : current as CurrentOutput,
      devices: devices == const $CopyWithPlaceholder()
          ? _value.devices
          // ignore: cast_nullable_to_non_nullable
          : devices as List<OutputInfo>,
    );
  }
}

extension $OutputsResponseCopyWith on OutputsResponse {
  /// Returns a callable class that can be used as follows: `instanceOfOutputsResponse.copyWith(...)` or like so:`instanceOfOutputsResponse.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$OutputsResponseCWProxy get copyWith => _$OutputsResponseCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OutputsResponse _$OutputsResponseFromJson(Map<String, dynamic> json) =>
    $checkedCreate('OutputsResponse', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['current', 'devices']);
      final val = OutputsResponse(
        current: $checkedConvert(
          'current',
          (v) => CurrentOutput.fromJson(v as Map<String, dynamic>),
        ),
        devices: $checkedConvert(
          'devices',
          (v) => (v as List<dynamic>)
              .map((e) => OutputInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$OutputsResponseToJson(OutputsResponse instance) =>
    <String, dynamic>{
      'current': instance.current.toJson(),
      'devices': instance.devices.map((e) => e.toJson()).toList(),
    };
