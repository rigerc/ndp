// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source_one_of3.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceOneOf3CWProxy {
  QueueSourceOneOf3 id(String id);

  QueueSourceOneOf3 type(QueueSourceOneOf3TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf3(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf3(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf3 call({String id, QueueSourceOneOf3TypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSourceOneOf3.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSourceOneOf3.copyWith.fieldName(...)`
class _$QueueSourceOneOf3CWProxyImpl implements _$QueueSourceOneOf3CWProxy {
  const _$QueueSourceOneOf3CWProxyImpl(this._value);

  final QueueSourceOneOf3 _value;

  @override
  QueueSourceOneOf3 id(String id) => this(id: id);

  @override
  QueueSourceOneOf3 type(QueueSourceOneOf3TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf3(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf3(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf3 call({
    Object? id = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return QueueSourceOneOf3(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as QueueSourceOneOf3TypeEnum,
    );
  }
}

extension $QueueSourceOneOf3CopyWith on QueueSourceOneOf3 {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSourceOneOf3.copyWith(...)` or like so:`instanceOfQueueSourceOneOf3.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceOneOf3CWProxy get copyWith =>
      _$QueueSourceOneOf3CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSourceOneOf3 _$QueueSourceOneOf3FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSourceOneOf3', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'type']);
      final val = QueueSourceOneOf3(
        id: $checkedConvert('id', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$QueueSourceOneOf3TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceOneOf3ToJson(QueueSourceOneOf3 instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': _$QueueSourceOneOf3TypeEnumEnumMap[instance.type]!,
    };

const _$QueueSourceOneOf3TypeEnumEnumMap = {
  QueueSourceOneOf3TypeEnum.artist: 'artist',
};
