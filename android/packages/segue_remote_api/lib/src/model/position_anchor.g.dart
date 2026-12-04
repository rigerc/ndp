// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'position_anchor.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PositionAnchorCWProxy {
  PositionAnchor atUnixMs(int atUnixMs);

  PositionAnchor positionMs(int positionMs);

  PositionAnchor rate(double rate);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PositionAnchor(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PositionAnchor(...).copyWith(id: 12, name: "My name")
  /// ````
  PositionAnchor call({int atUnixMs, int positionMs, double rate});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPositionAnchor.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPositionAnchor.copyWith.fieldName(...)`
class _$PositionAnchorCWProxyImpl implements _$PositionAnchorCWProxy {
  const _$PositionAnchorCWProxyImpl(this._value);

  final PositionAnchor _value;

  @override
  PositionAnchor atUnixMs(int atUnixMs) => this(atUnixMs: atUnixMs);

  @override
  PositionAnchor positionMs(int positionMs) => this(positionMs: positionMs);

  @override
  PositionAnchor rate(double rate) => this(rate: rate);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PositionAnchor(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PositionAnchor(...).copyWith(id: 12, name: "My name")
  /// ````
  PositionAnchor call({
    Object? atUnixMs = const $CopyWithPlaceholder(),
    Object? positionMs = const $CopyWithPlaceholder(),
    Object? rate = const $CopyWithPlaceholder(),
  }) {
    return PositionAnchor(
      atUnixMs: atUnixMs == const $CopyWithPlaceholder()
          ? _value.atUnixMs
          // ignore: cast_nullable_to_non_nullable
          : atUnixMs as int,
      positionMs: positionMs == const $CopyWithPlaceholder()
          ? _value.positionMs
          // ignore: cast_nullable_to_non_nullable
          : positionMs as int,
      rate: rate == const $CopyWithPlaceholder()
          ? _value.rate
          // ignore: cast_nullable_to_non_nullable
          : rate as double,
    );
  }
}

extension $PositionAnchorCopyWith on PositionAnchor {
  /// Returns a callable class that can be used as follows: `instanceOfPositionAnchor.copyWith(...)` or like so:`instanceOfPositionAnchor.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PositionAnchorCWProxy get copyWith => _$PositionAnchorCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PositionAnchor _$PositionAnchorFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PositionAnchor', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['atUnixMs', 'positionMs', 'rate']);
      final val = PositionAnchor(
        atUnixMs: $checkedConvert('atUnixMs', (v) => (v as num).toInt()),
        positionMs: $checkedConvert('positionMs', (v) => (v as num).toInt()),
        rate: $checkedConvert('rate', (v) => (v as num).toDouble()),
      );
      return val;
    });

Map<String, dynamic> _$PositionAnchorToJson(PositionAnchor instance) =>
    <String, dynamic>{
      'atUnixMs': instance.atUnixMs,
      'positionMs': instance.positionMs,
      'rate': instance.rate,
    };
