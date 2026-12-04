// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source_one_of4.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceOneOf4CWProxy {
  QueueSourceOneOf4 ids(List<String> ids);

  QueueSourceOneOf4 name(String? name);

  QueueSourceOneOf4 type(QueueSourceOneOf4TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf4(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf4(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf4 call({
    List<String> ids,
    String? name,
    QueueSourceOneOf4TypeEnum type,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSourceOneOf4.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSourceOneOf4.copyWith.fieldName(...)`
class _$QueueSourceOneOf4CWProxyImpl implements _$QueueSourceOneOf4CWProxy {
  const _$QueueSourceOneOf4CWProxyImpl(this._value);

  final QueueSourceOneOf4 _value;

  @override
  QueueSourceOneOf4 ids(List<String> ids) => this(ids: ids);

  @override
  QueueSourceOneOf4 name(String? name) => this(name: name);

  @override
  QueueSourceOneOf4 type(QueueSourceOneOf4TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceOneOf4(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceOneOf4(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceOneOf4 call({
    Object? ids = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return QueueSourceOneOf4(
      ids: ids == const $CopyWithPlaceholder()
          ? _value.ids
          // ignore: cast_nullable_to_non_nullable
          : ids as List<String>,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String?,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as QueueSourceOneOf4TypeEnum,
    );
  }
}

extension $QueueSourceOneOf4CopyWith on QueueSourceOneOf4 {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSourceOneOf4.copyWith(...)` or like so:`instanceOfQueueSourceOneOf4.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceOneOf4CWProxy get copyWith =>
      _$QueueSourceOneOf4CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSourceOneOf4 _$QueueSourceOneOf4FromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSourceOneOf4', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['ids', 'type']);
      final val = QueueSourceOneOf4(
        ids: $checkedConvert(
          'ids',
          (v) => (v as List<dynamic>).map((e) => e as String).toList(),
        ),
        name: $checkedConvert('name', (v) => v as String?),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$QueueSourceOneOf4TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceOneOf4ToJson(QueueSourceOneOf4 instance) =>
    <String, dynamic>{
      'ids': instance.ids,
      'name': ?instance.name,
      'type': _$QueueSourceOneOf4TypeEnumEnumMap[instance.type]!,
    };

const _$QueueSourceOneOf4TypeEnumEnumMap = {
  QueueSourceOneOf4TypeEnum.songs: 'songs',
};
