// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'create_smart_playlist.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$CreateSmartPlaylistCWProxy {
  CreateSmartPlaylist comment(String? comment);

  CreateSmartPlaylist criteria(Object criteria);

  CreateSmartPlaylist name(String name);

  CreateSmartPlaylist public(bool public);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CreateSmartPlaylist(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CreateSmartPlaylist(...).copyWith(id: 12, name: "My name")
  /// ````
  CreateSmartPlaylist call({
    String? comment,
    Object criteria,
    String name,
    bool public,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfCreateSmartPlaylist.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfCreateSmartPlaylist.copyWith.fieldName(...)`
class _$CreateSmartPlaylistCWProxyImpl implements _$CreateSmartPlaylistCWProxy {
  const _$CreateSmartPlaylistCWProxyImpl(this._value);

  final CreateSmartPlaylist _value;

  @override
  CreateSmartPlaylist comment(String? comment) => this(comment: comment);

  @override
  CreateSmartPlaylist criteria(Object criteria) => this(criteria: criteria);

  @override
  CreateSmartPlaylist name(String name) => this(name: name);

  @override
  CreateSmartPlaylist public(bool public) => this(public: public);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `CreateSmartPlaylist(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// CreateSmartPlaylist(...).copyWith(id: 12, name: "My name")
  /// ````
  CreateSmartPlaylist call({
    Object? comment = const $CopyWithPlaceholder(),
    Object? criteria = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
    Object? public = const $CopyWithPlaceholder(),
  }) {
    return CreateSmartPlaylist(
      comment: comment == const $CopyWithPlaceholder()
          ? _value.comment
          // ignore: cast_nullable_to_non_nullable
          : comment as String?,
      criteria: criteria == const $CopyWithPlaceholder()
          ? _value.criteria
          // ignore: cast_nullable_to_non_nullable
          : criteria as Object,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
      public: public == const $CopyWithPlaceholder()
          ? _value.public
          // ignore: cast_nullable_to_non_nullable
          : public as bool,
    );
  }
}

extension $CreateSmartPlaylistCopyWith on CreateSmartPlaylist {
  /// Returns a callable class that can be used as follows: `instanceOfCreateSmartPlaylist.copyWith(...)` or like so:`instanceOfCreateSmartPlaylist.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$CreateSmartPlaylistCWProxy get copyWith =>
      _$CreateSmartPlaylistCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CreateSmartPlaylist _$CreateSmartPlaylistFromJson(Map<String, dynamic> json) =>
    $checkedCreate('CreateSmartPlaylist', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['criteria', 'name', 'public']);
      final val = CreateSmartPlaylist(
        comment: $checkedConvert('comment', (v) => v as String?),
        criteria: $checkedConvert('criteria', (v) => v as Object),
        name: $checkedConvert('name', (v) => v as String),
        public: $checkedConvert('public', (v) => v as bool),
      );
      return val;
    });

Map<String, dynamic> _$CreateSmartPlaylistToJson(
  CreateSmartPlaylist instance,
) => <String, dynamic>{
  'comment': ?instance.comment,
  'criteria': instance.criteria,
  'name': instance.name,
  'public': instance.public,
};
