// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryInfoCWProxy {
  LibraryInfo id(int id);

  LibraryInfo name(String name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryInfo call({int id, String name});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryInfo.copyWith.fieldName(...)`
class _$LibraryInfoCWProxyImpl implements _$LibraryInfoCWProxy {
  const _$LibraryInfoCWProxyImpl(this._value);

  final LibraryInfo _value;

  @override
  LibraryInfo id(int id) => this(id: id);

  @override
  LibraryInfo name(String name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryInfo call({
    Object? id = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return LibraryInfo(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as int,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
    );
  }
}

extension $LibraryInfoCopyWith on LibraryInfo {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryInfo.copyWith(...)` or like so:`instanceOfLibraryInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryInfoCWProxy get copyWith => _$LibraryInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryInfo _$LibraryInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryInfo', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'name']);
      final val = LibraryInfo(
        id: $checkedConvert('id', (v) => (v as num).toInt()),
        name: $checkedConvert('name', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$LibraryInfoToJson(LibraryInfo instance) =>
    <String, dynamic>{'id': instance.id, 'name': instance.name};
