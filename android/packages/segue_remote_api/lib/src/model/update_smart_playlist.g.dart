// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'update_smart_playlist.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$UpdateSmartPlaylistCWProxy {
  UpdateSmartPlaylist comment(String? comment);

  UpdateSmartPlaylist criteria(Object? criteria);

  UpdateSmartPlaylist name(String? name);

  UpdateSmartPlaylist public(bool? public);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `UpdateSmartPlaylist(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// UpdateSmartPlaylist(...).copyWith(id: 12, name: "My name")
  /// ````
  UpdateSmartPlaylist call({
    String? comment,
    Object? criteria,
    String? name,
    bool? public,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfUpdateSmartPlaylist.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfUpdateSmartPlaylist.copyWith.fieldName(...)`
class _$UpdateSmartPlaylistCWProxyImpl implements _$UpdateSmartPlaylistCWProxy {
  const _$UpdateSmartPlaylistCWProxyImpl(this._value);

  final UpdateSmartPlaylist _value;

  @override
  UpdateSmartPlaylist comment(String? comment) => this(comment: comment);

  @override
  UpdateSmartPlaylist criteria(Object? criteria) => this(criteria: criteria);

  @override
  UpdateSmartPlaylist name(String? name) => this(name: name);

  @override
  UpdateSmartPlaylist public(bool? public) => this(public: public);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `UpdateSmartPlaylist(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// UpdateSmartPlaylist(...).copyWith(id: 12, name: "My name")
  /// ````
  UpdateSmartPlaylist call({
    Object? comment = const $CopyWithPlaceholder(),
    Object? criteria = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? public = const $CopyWithPlaceholder(),
  }) {
    return UpdateSmartPlaylist(
      comment: comment == const $CopyWithPlaceholder()
          ? _value.comment
          // ignore: cast_nullable_to_non_nullable
          : comment as String?,
      criteria: criteria == const $CopyWithPlaceholder()
          ? _value.criteria
          // ignore: cast_nullable_to_non_nullable
          : criteria as Object?,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String?,
      public: public == const $CopyWithPlaceholder()
          ? _value.public
          // ignore: cast_nullable_to_non_nullable
          : public as bool?,
    );
  }
}

extension $UpdateSmartPlaylistCopyWith on UpdateSmartPlaylist {
  /// Returns a callable class that can be used as follows: `instanceOfUpdateSmartPlaylist.copyWith(...)` or like so:`instanceOfUpdateSmartPlaylist.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$UpdateSmartPlaylistCWProxy get copyWith =>
      _$UpdateSmartPlaylistCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UpdateSmartPlaylist _$UpdateSmartPlaylistFromJson(Map<String, dynamic> json) =>
    $checkedCreate('UpdateSmartPlaylist', json, ($checkedConvert) {
      final val = UpdateSmartPlaylist(
        comment: $checkedConvert('comment', (v) => v as String?),
        criteria: $checkedConvert('criteria', (v) => v),
        name: $checkedConvert('name', (v) => v as String?),
        public: $checkedConvert('public', (v) => v as bool?),
      );
      return val;
    });

Map<String, dynamic> _$UpdateSmartPlaylistToJson(
  UpdateSmartPlaylist instance,
) => <String, dynamic>{
  'comment': ?instance.comment,
  'criteria': ?instance.criteria,
  'name': ?instance.name,
  'public': ?instance.public,
};
