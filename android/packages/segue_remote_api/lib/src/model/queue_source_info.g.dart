// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_source_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueSourceInfoCWProxy {
  QueueSourceInfo id(String? id);

  QueueSourceInfo kind(SourceKind kind);

  QueueSourceInfo name(String? name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceInfo call({String? id, SourceKind kind, String? name});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueSourceInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueSourceInfo.copyWith.fieldName(...)`
class _$QueueSourceInfoCWProxyImpl implements _$QueueSourceInfoCWProxy {
  const _$QueueSourceInfoCWProxyImpl(this._value);

  final QueueSourceInfo _value;

  @override
  QueueSourceInfo id(String? id) => this(id: id);

  @override
  QueueSourceInfo kind(SourceKind kind) => this(kind: kind);

  @override
  QueueSourceInfo name(String? name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueSourceInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueSourceInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueSourceInfo call({
    Object? id = const $CopyWithPlaceholder(),
    Object? kind = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return QueueSourceInfo(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String?,
      kind: kind == const $CopyWithPlaceholder()
          ? _value.kind
          // ignore: cast_nullable_to_non_nullable
          : kind as SourceKind,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String?,
    );
  }
}

extension $QueueSourceInfoCopyWith on QueueSourceInfo {
  /// Returns a callable class that can be used as follows: `instanceOfQueueSourceInfo.copyWith(...)` or like so:`instanceOfQueueSourceInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueSourceInfoCWProxy get copyWith => _$QueueSourceInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueSourceInfo _$QueueSourceInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueSourceInfo', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['kind']);
      final val = QueueSourceInfo(
        id: $checkedConvert('id', (v) => v as String?),
        kind: $checkedConvert(
          'kind',
          (v) => $enumDecode(_$SourceKindEnumMap, v),
        ),
        name: $checkedConvert('name', (v) => v as String?),
      );
      return val;
    });

Map<String, dynamic> _$QueueSourceInfoToJson(QueueSourceInfo instance) =>
    <String, dynamic>{
      'id': ?instance.id,
      'kind': _$SourceKindEnumMap[instance.kind]!,
      'name': ?instance.name,
    };

const _$SourceKindEnumMap = {
  SourceKind.album: 'album',
  SourceKind.playlist: 'playlist',
  SourceKind.smartPlaylist: 'smartPlaylist',
  SourceKind.songs: 'songs',
  SourceKind.artist: 'artist',
  SourceKind.restored: 'restored',
};
