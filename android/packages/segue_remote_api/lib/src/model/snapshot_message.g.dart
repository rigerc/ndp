// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'snapshot_message.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$SnapshotMessageCWProxy {
  SnapshotMessage data(Snapshot data);

  SnapshotMessage seq(int seq);

  SnapshotMessage type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SnapshotMessage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SnapshotMessage(...).copyWith(id: 12, name: "My name")
  /// ````
  SnapshotMessage call({Snapshot data, int seq, String type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfSnapshotMessage.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfSnapshotMessage.copyWith.fieldName(...)`
class _$SnapshotMessageCWProxyImpl implements _$SnapshotMessageCWProxy {
  const _$SnapshotMessageCWProxyImpl(this._value);

  final SnapshotMessage _value;

  @override
  SnapshotMessage data(Snapshot data) => this(data: data);

  @override
  SnapshotMessage seq(int seq) => this(seq: seq);

  @override
  SnapshotMessage type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `SnapshotMessage(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// SnapshotMessage(...).copyWith(id: 12, name: "My name")
  /// ````
  SnapshotMessage call({
    Object? data = const $CopyWithPlaceholder(),
    Object? seq = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return SnapshotMessage(
      data: data == const $CopyWithPlaceholder()
          ? _value.data
          // ignore: cast_nullable_to_non_nullable
          : data as Snapshot,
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

extension $SnapshotMessageCopyWith on SnapshotMessage {
  /// Returns a callable class that can be used as follows: `instanceOfSnapshotMessage.copyWith(...)` or like so:`instanceOfSnapshotMessage.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$SnapshotMessageCWProxy get copyWith => _$SnapshotMessageCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SnapshotMessage _$SnapshotMessageFromJson(Map<String, dynamic> json) =>
    $checkedCreate('SnapshotMessage', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['data', 'seq', 'type']);
      final val = SnapshotMessage(
        data: $checkedConvert(
          'data',
          (v) => Snapshot.fromJson(v as Map<String, dynamic>),
        ),
        seq: $checkedConvert('seq', (v) => (v as num).toInt()),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$SnapshotMessageToJson(SnapshotMessage instance) =>
    <String, dynamic>{
      'data': instance.data.toJson(),
      'seq': instance.seq,
      'type': instance.type,
    };
