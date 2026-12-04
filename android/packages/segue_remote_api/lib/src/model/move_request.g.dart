// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'move_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$MoveRequestCWProxy {
  MoveRequest from(int from);

  MoveRequest to(int to);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `MoveRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// MoveRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  MoveRequest call({int from, int to});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfMoveRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfMoveRequest.copyWith.fieldName(...)`
class _$MoveRequestCWProxyImpl implements _$MoveRequestCWProxy {
  const _$MoveRequestCWProxyImpl(this._value);

  final MoveRequest _value;

  @override
  MoveRequest from(int from) => this(from: from);

  @override
  MoveRequest to(int to) => this(to: to);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `MoveRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// MoveRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  MoveRequest call({
    Object? from = const $CopyWithPlaceholder(),
    Object? to = const $CopyWithPlaceholder(),
  }) {
    return MoveRequest(
      from: from == const $CopyWithPlaceholder()
          ? _value.from
          // ignore: cast_nullable_to_non_nullable
          : from as int,
      to: to == const $CopyWithPlaceholder()
          ? _value.to
          // ignore: cast_nullable_to_non_nullable
          : to as int,
    );
  }
}

extension $MoveRequestCopyWith on MoveRequest {
  /// Returns a callable class that can be used as follows: `instanceOfMoveRequest.copyWith(...)` or like so:`instanceOfMoveRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$MoveRequestCWProxy get copyWith => _$MoveRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MoveRequest _$MoveRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('MoveRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['from', 'to']);
      final val = MoveRequest(
        from: $checkedConvert('from', (v) => (v as num).toInt()),
        to: $checkedConvert('to', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$MoveRequestToJson(MoveRequest instance) =>
    <String, dynamic>{'from': instance.from, 'to': instance.to};
