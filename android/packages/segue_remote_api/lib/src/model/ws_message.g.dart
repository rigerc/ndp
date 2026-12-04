// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'ws_message.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$WsMessageCWProxy {
  WsMessage data(LibraryEvent data);

  WsMessage seq(int seq);

  WsMessage type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `WsMessage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// WsMessage(...).copyWith(id: 12, name: "My name")
  /// ````
  WsMessage call({LibraryEvent data, int seq, String type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfWsMessage.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfWsMessage.copyWith.fieldName(...)`
class _$WsMessageCWProxyImpl implements _$WsMessageCWProxy {
  const _$WsMessageCWProxyImpl(this._value);

  final WsMessage _value;

  @override
  WsMessage data(LibraryEvent data) => this(data: data);

  @override
  WsMessage seq(int seq) => this(seq: seq);

  @override
  WsMessage type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `WsMessage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// WsMessage(...).copyWith(id: 12, name: "My name")
  /// ````
  WsMessage call({
    Object? data = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return WsMessage(
      data: data == const $CopyWithPlaceholder()
          ? _value.data
          // ignore: cast_nullable_to_non_nullable
          : data as LibraryEvent,
      seq: seq == const $CopyWithPlaceholder()
          ? _value.seq
          // ignore: cast_nullable_to_non_nullable
          : seq as int,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as String,
    );
  }
}

extension $WsMessageCopyWith on WsMessage {
  /// Returns a callable class that can be used as follows: `instanceOfWsMessage.copyWith(...)` or like so:`instanceOfWsMessage.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$WsMessageCWProxy get copyWith => _$WsMessageCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WsMessage _$WsMessageFromJson(Map<String, dynamic> json) =>
    $checkedCreate('WsMessage', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['data', 'seq', 'type']);
      final val = WsMessage(
        data: $checkedConvert(
          'data',
          (v) => LibraryEvent.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$WsMessageToJson(WsMessage instance) => <String, dynamic>{
  'data': instance.data.toJson(),
  'seq': instance.seq,
  'type': instance.type,
};
