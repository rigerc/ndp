// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'playlist_list.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$PlaylistListCWProxy {
  PlaylistList items(List<PlaylistInfo> items);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaylistList(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaylistList(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaylistList call({List<PlaylistInfo> items});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfPlaylistList.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfPlaylistList.copyWith.fieldName(...)`
class _$PlaylistListCWProxyImpl implements _$PlaylistListCWProxy {
  const _$PlaylistListCWProxyImpl(this._value);

  final PlaylistList _value;

  @override
  PlaylistList items(List<PlaylistInfo> items) => this(items: items);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `PlaylistList(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// PlaylistList(...).copyWith(id: 12, name: "My name")
  /// ````
  PlaylistList call({Object? items = const $CopyWithPlaceholder()}) {
    return PlaylistList(
      items: items == const $CopyWithPlaceholder()
          ? _value.items
          // ignore: cast_nullable_to_non_nullable
          : items as List<PlaylistInfo>,
    );
  }
}

extension $PlaylistListCopyWith on PlaylistList {
  /// Returns a callable class that can be used as follows: `instanceOfPlaylistList.copyWith(...)` or like so:`instanceOfPlaylistList.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$PlaylistListCWProxy get copyWith => _$PlaylistListCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PlaylistList _$PlaylistListFromJson(Map<String, dynamic> json) =>
    $checkedCreate('PlaylistList', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['items']);
      final val = PlaylistList(
        items: $checkedConvert(
          'items',
          (v) => (v as List<dynamic>)
              .map((e) => PlaylistInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$PlaylistListToJson(PlaylistList instance) =>
    <String, dynamic>{'items': instance.items.map((e) => e.toJson()).toList()};
