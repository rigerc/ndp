// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event_one_of4.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventOneOf4CWProxy {
  LibraryEventOneOf4 id(String id);

  LibraryEventOneOf4 type(LibraryEventOneOf4TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf4(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf4(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf4 call({String id, LibraryEventOneOf4TypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEventOneOf4.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEventOneOf4.copyWith.fieldName(...)`
class _$LibraryEventOneOf4CWProxyImpl implements _$LibraryEventOneOf4CWProxy {
  const _$LibraryEventOneOf4CWProxyImpl(this._value);

  final LibraryEventOneOf4 _value;

  @override
  LibraryEventOneOf4 id(String id) => this(id: id);

  @override
  LibraryEventOneOf4 type(LibraryEventOneOf4TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf4(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf4(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf4 call({
    Object? id = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return LibraryEventOneOf4(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventOneOf4TypeEnum,
    );
  }
}

extension $LibraryEventOneOf4CopyWith on LibraryEventOneOf4 {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEventOneOf4.copyWith(...)` or like so:`instanceOfLibraryEventOneOf4.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventOneOf4CWProxy get copyWith =>
      _$LibraryEventOneOf4CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEventOneOf4 _$LibraryEventOneOf4FromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEventOneOf4', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'type']);
      final val = LibraryEventOneOf4(
        id: $checkedConvert('id', (v) => v as String),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventOneOf4TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventOneOf4ToJson(LibraryEventOneOf4 instance) =>
    <String, dynamic>{
      'id': instance.id,
      'type': _$LibraryEventOneOf4TypeEnumEnumMap[instance.type]!,
    };

const _$LibraryEventOneOf4TypeEnumEnumMap = {
  LibraryEventOneOf4TypeEnum.songChanged: 'songChanged',
};
