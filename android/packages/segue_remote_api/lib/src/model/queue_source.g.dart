// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceCWProxy {
  QueueSource id(String id);

  QueueSource type(QueueSourceTypeEnum type);

  QueueSource ids(List<String> ids);

  QueueSource name(String? name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSource(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSource(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSource call({
    String id,
    QueueSourceTypeEnum type,
    List<String> ids,
    String? name,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSource.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSource.copyWith.fieldName(...)`
class _$QueueSourceCWProxyImpl implements _$QueueSourceCWProxy {
  const _$QueueSourceCWProxyImpl(this._value);

  final QueueSource _value;

  @override
  QueueSource id(String id) => this(id: id);

  @override
  QueueSource type(QueueSourceTypeEnum type) => this(type: type);

  @override
  QueueSource ids(List<String> ids) => this(ids: ids);

  @override
  QueueSource name(String? name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSource(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSource(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSource call({
    Object? id = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
    Object? ids = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return QueueSource(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as QueueSourceTypeEnum,
      ids: ids == const $CopyWithPlaceholder()
          ? _value.ids
          // ignore: cast_nullable_to_non_nullable
          : ids as List<String>,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String?,
    );
  }
}

extension $QueueSourceCopyWith on QueueSource {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSource.copyWith(...)` or like so:`instanceOfQueueSource.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceCWProxy get copyWith => _$QueueSourceCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSource _$QueueSourceFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSource', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'type', 'ids']);
      final val = QueueSource(
        id: $checkedConvert('id', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$QueueSourceTypeEnumEnumMap, v),
        ),
        ids: $checkedConvert(
          'ids',
          (v) => (v as List<dynamic>).map((e) => e as String).toList(),
        ),
        name: $checkedConvert('name', (v) => v as String?),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceToJson(QueueSource instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': _$QueueSourceTypeEnumEnumMap[instance.type]!,
      'ids': instance.ids,
      'name': ?instance.name,
    };

const _$QueueSourceTypeEnumEnumMap = {
  QueueSourceTypeEnum.album: 'album',
  QueueSourceTypeEnum.playlist: 'playlist',
  QueueSourceTypeEnum.smartPlaylist: 'smartPlaylist',
  QueueSourceTypeEnum.artist: 'artist',
  QueueSourceTypeEnum.songs: 'songs',
};
