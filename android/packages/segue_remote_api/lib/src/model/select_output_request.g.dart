// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'select_output_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SelectOutputRequestCWProxy {
  SelectOutputRequest device(String? device);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SelectOutputRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SelectOutputRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  SelectOutputRequest call({String? device});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSelectOutputRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSelectOutputRequest.copyWith.fieldName(...)`
class _$SelectOutputRequestCWProxyImpl implements _$SelectOutputRequestCWProxy {
  const _$SelectOutputRequestCWProxyImpl(this._value);

  final SelectOutputRequest _value;

  @override
  SelectOutputRequest device(String? device) => this(device: device);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SelectOutputRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SelectOutputRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  SelectOutputRequest call({Object? device = const $CopyWithPlaceholder()}) {
    return SelectOutputRequest(
      device: device == const $CopyWithPlaceholder()
          ? _value.device
          // ignore: cast_nullable_to_non_nullable
          : device as String?,
    );
  }
}

extension $SelectOutputRequestCopyWith on SelectOutputRequest {
  /// Returns a callable class that can be used as follows: `instanceOfSelectOutputRequest.copyWith(...)` or like so:`instanceOfSelectOutputRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SelectOutputRequestCWProxy get copyWith =>
      _$SelectOutputRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SelectOutputRequest _$SelectOutputRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SelectOutputRequest', json, ($checkedConvert) {
      final val = SelectOutputRequest(
        device: $checkedConvert('device', (v) => v as String?),
      );
      return val;
    });

Map<String, dynamic> _$SelectOutputRequestToJson(
  SelectOutputRequest instance,
) => <String, dynamic>{'device': ?instance.device};
