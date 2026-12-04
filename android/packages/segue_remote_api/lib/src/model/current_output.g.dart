// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'current_output.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$CurrentOutputCWProxy {
  CurrentOutput device(String? device);

  CurrentOutput name(String? name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CurrentOutput(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CurrentOutput(...).copyWith(id: 12, name: "My name")
  /// ````
  CurrentOutput call({String? device, String? name});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfCurrentOutput.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfCurrentOutput.copyWith.fieldName(...)`
class _$CurrentOutputCWProxyImpl implements _$CurrentOutputCWProxy {
  const _$CurrentOutputCWProxyImpl(this._value);

  final CurrentOutput _value;

  @override
  CurrentOutput device(String? device) => this(device: device);

  @override
  CurrentOutput name(String? name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CurrentOutput(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CurrentOutput(...).copyWith(id: 12, name: "My name")
  /// ````
  CurrentOutput call({
    Object? device = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return CurrentOutput(
      device: device == const $CopyWithPlaceholder()
          ? _value.device
          // ignore: cast_nullable_to_non_nullable
          : device as String?,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String?,
    );
  }
}

extension $CurrentOutputCopyWith on CurrentOutput {
  /// Returns a callable class that can be used as follows: `instanceOfCurrentOutput.copyWith(...)` or like so:`instanceOfCurrentOutput.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$CurrentOutputCWProxy get copyWith => _$CurrentOutputCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CurrentOutput _$CurrentOutputFromJson(Map<String, dynamic> json) =>
    $checkedCreate('CurrentOutput', json, ($checkedConvert) {
      final val = CurrentOutput(
        device: $checkedConvert('device', (v) => v as String?),
        name: $checkedConvert('name', (v) => v as String?),
      );
      return val;
    });

Map<String, dynamic> _$CurrentOutputToJson(CurrentOutput instance) =>
    <String, dynamic>{'device': ?instance.device, 'name': ?instance.name};
