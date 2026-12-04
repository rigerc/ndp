// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'seek_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SeekRequestCWProxy {
  SeekRequest positionMs(int positionMs);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SeekRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SeekRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  SeekRequest call({int positionMs});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSeekRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSeekRequest.copyWith.fieldName(...)`
class _$SeekRequestCWProxyImpl implements _$SeekRequestCWProxy {
  const _$SeekRequestCWProxyImpl(this._value);

  final SeekRequest _value;

  @override
  SeekRequest positionMs(int positionMs) => this(positionMs: positionMs);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SeekRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SeekRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  SeekRequest call({Object? positionMs = const $CopyWithPlaceholder()}) {
    return SeekRequest(
      positionMs: positionMs == const $CopyWithPlaceholder()
          ? _value.positionMs
          // ignore: cast_nullable_to_non_nullable
          : positionMs as int,
    );
  }
}

extension $SeekRequestCopyWith on SeekRequest {
  /// Returns a callable class that can be used as follows: `instanceOfSeekRequest.copyWith(...)` or like so:`instanceOfSeekRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SeekRequestCWProxy get copyWith => _$SeekRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SeekRequest _$SeekRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SeekRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['positionMs']);
      final val = SeekRequest(
        positionMs: $checkedConvert('positionMs', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$SeekRequestToJson(SeekRequest instance) =>
    <String, dynamic>{'positionMs': instance.positionMs};
