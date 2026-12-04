// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source_one_of.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceOneOfCWProxy {
  QueueSourceOneOf id(String id);

  QueueSourceOneOf type(QueueSourceOneOfTypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf call({String id, QueueSourceOneOfTypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSourceOneOf.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSourceOneOf.copyWith.fieldName(...)`
class _$QueueSourceOneOfCWProxyImpl implements _$QueueSourceOneOfCWProxy {
  const _$QueueSourceOneOfCWProxyImpl(this._value);

  final QueueSourceOneOf _value;

  @override
  QueueSourceOneOf id(String id) => this(id: id);

  @override
  QueueSourceOneOf type(QueueSourceOneOfTypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf call({
    Object? id = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return QueueSourceOneOf(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as QueueSourceOneOfTypeEnum,
    );
  }
}

extension $QueueSourceOneOfCopyWith on QueueSourceOneOf {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSourceOneOf.copyWith(...)` or like so:`instanceOfQueueSourceOneOf.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceOneOfCWProxy get copyWith => _$QueueSourceOneOfCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSourceOneOf _$QueueSourceOneOfFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSourceOneOf', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'type']);
      final val = QueueSourceOneOf(
        id: $checkedConvert('id', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$QueueSourceOneOfTypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceOneOfToJson(QueueSourceOneOf instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': _$QueueSourceOneOfTypeEnumEnumMap[instance.type]!,
    };

const _$QueueSourceOneOfTypeEnumEnumMap = {
  QueueSourceOneOfTypeEnum.album: 'album',
};
