// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'created_playlist.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$CreatedPlaylistCWProxy {
  CreatedPlaylist id(String id);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CreatedPlaylist(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CreatedPlaylist(...).copyWith(id: 12, name: "My name")
  /// ````
  CreatedPlaylist call({String id});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfCreatedPlaylist.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfCreatedPlaylist.copyWith.fieldName(...)`
class _$CreatedPlaylistCWProxyImpl implements _$CreatedPlaylistCWProxy {
  const _$CreatedPlaylistCWProxyImpl(this._value);

  final CreatedPlaylist _value;

  @override
  CreatedPlaylist id(String id) => this(id: id);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CreatedPlaylist(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CreatedPlaylist(...).copyWith(id: 12, name: "My name")
  /// ````
  CreatedPlaylist call({Object? id = const $CopyWithPlaceholder()}) {
    return CreatedPlaylist(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
    );
  }
}

extension $CreatedPlaylistCopyWith on CreatedPlaylist {
  /// Returns a callable class that can be used as follows: `instanceOfCreatedPlaylist.copyWith(...)` or like so:`instanceOfCreatedPlaylist.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$CreatedPlaylistCWProxy get copyWith => _$CreatedPlaylistCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CreatedPlaylist _$CreatedPlaylistFromJson(Map<String, dynamic> json) =>
    $checkedCreate('CreatedPlaylist', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id']);
      final val = CreatedPlaylist(
        id: $checkedConvert('id', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$CreatedPlaylistToJson(CreatedPlaylist instance) =>
    <String, dynamic>{'id': instance.id};
