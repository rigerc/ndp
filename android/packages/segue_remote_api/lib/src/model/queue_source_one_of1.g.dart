// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source_one_of1.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceOneOf1CWProxy {
  QueueSourceOneOf1 id(String id);

  QueueSourceOneOf1 type(QueueSourceOneOf1TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf1 call({String id, QueueSourceOneOf1TypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSourceOneOf1.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSourceOneOf1.copyWith.fieldName(...)`
class _$QueueSourceOneOf1CWProxyImpl implements _$QueueSourceOneOf1CWProxy {
  const _$QueueSourceOneOf1CWProxyImpl(this._value);

  final QueueSourceOneOf1 _value;

  @override
  QueueSourceOneOf1 id(String id) => this(id: id);

  @override
  QueueSourceOneOf1 type(QueueSourceOneOf1TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf1 call({
    Object? id = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return QueueSourceOneOf1(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as QueueSourceOneOf1TypeEnum,
    );
  }
}

extension $QueueSourceOneOf1CopyWith on QueueSourceOneOf1 {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSourceOneOf1.copyWith(...)` or like so:`instanceOfQueueSourceOneOf1.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceOneOf1CWProxy get copyWith =>
      _$QueueSourceOneOf1CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSourceOneOf1 _$QueueSourceOneOf1FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSourceOneOf1', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'type']);
      final val = QueueSourceOneOf1(
        id: $checkedConvert('id', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$QueueSourceOneOf1TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceOneOf1ToJson(QueueSourceOneOf1 instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': _$QueueSourceOneOf1TypeEnumEnumMap[instance.type]!,
    };

const _$QueueSourceOneOf1TypeEnumEnumMap = {
  QueueSourceOneOf1TypeEnum.playlist: 'playlist',
};
