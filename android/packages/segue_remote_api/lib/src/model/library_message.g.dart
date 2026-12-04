// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_message.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryMessageCWProxy {
  LibraryMessage data(LibraryEvent data);

  LibraryMessage seq(int seq);

  LibraryMessage type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryMessage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryMessage(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryMessage call({LibraryEvent data, int seq, String type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryMessage.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryMessage.copyWith.fieldName(...)`
class _$LibraryMessageCWProxyImpl implements _$LibraryMessageCWProxy {
  const _$LibraryMessageCWProxyImpl(this._value);

  final LibraryMessage _value;

  @override
  LibraryMessage data(LibraryEvent data) => this(data: data);

  @override
  LibraryMessage seq(int seq) => this(seq: seq);

  @override
  LibraryMessage type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryMessage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryMessage(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryMessage call({
    Object? data = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return LibraryMessage(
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

extension $LibraryMessageCopyWith on LibraryMessage {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryMessage.copyWith(...)` or like so:`instanceOfLibraryMessage.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryMessageCWProxy get copyWith => _$LibraryMessageCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryMessage _$LibraryMessageFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryMessage', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['data', 'seq', 'type']);
      final val = LibraryMessage(
        data: $checkedConvert(
          'data',
          (v) => LibraryEvent.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$LibraryMessageToJson(LibraryMessage instance) =>
    <String, dynamic>{
      'data': instance.data.toJson(),
      'seq': instance.seq,
      'type': instance.type,
    };
