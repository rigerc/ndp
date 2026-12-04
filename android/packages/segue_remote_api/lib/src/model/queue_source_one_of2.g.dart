// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source_one_of2.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceOneOf2CWProxy {
  QueueSourceOneOf2 id(String id);

  QueueSourceOneOf2 type(QueueSourceOneOf2TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf2(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf2(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf2 call({String id, QueueSourceOneOf2TypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSourceOneOf2.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSourceOneOf2.copyWith.fieldName(...)`
class _$QueueSourceOneOf2CWProxyImpl implements _$QueueSourceOneOf2CWProxy {
  const _$QueueSourceOneOf2CWProxyImpl(this._value);

  final QueueSourceOneOf2 _value;

  @override
  QueueSourceOneOf2 id(String id) => this(id: id);

  @override
  QueueSourceOneOf2 type(QueueSourceOneOf2TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf2(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf2(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf2 call({
    Object? id = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return QueueSourceOneOf2(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as QueueSourceOneOf2TypeEnum,
    );
  }
}

extension $QueueSourceOneOf2CopyWith on QueueSourceOneOf2 {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSourceOneOf2.copyWith(...)` or like so:`instanceOfQueueSourceOneOf2.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceOneOf2CWProxy get copyWith =>
      _$QueueSourceOneOf2CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSourceOneOf2 _$QueueSourceOneOf2FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSourceOneOf2', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'type']);
      final val = QueueSourceOneOf2(
        id: $checkedConvert('id', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$QueueSourceOneOf2TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceOneOf2ToJson(QueueSourceOneOf2 instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': _$QueueSourceOneOf2TypeEnumEnumMap[instance.type]!,
    };

const _$QueueSourceOneOf2TypeEnumEnumMap = {
  QueueSourceOneOf2TypeEnum.smartPlaylist: 'smartPlaylist',
};
