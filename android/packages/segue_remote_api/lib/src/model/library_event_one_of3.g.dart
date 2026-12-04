// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event_one_of3.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventOneOf3CWProxy {
  LibraryEventOneOf3 type(LibraryEventOneOf3TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf3(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf3(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf3 call({LibraryEventOneOf3TypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEventOneOf3.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEventOneOf3.copyWith.fieldName(...)`
class _$LibraryEventOneOf3CWProxyImpl implements _$LibraryEventOneOf3CWProxy {
  const _$LibraryEventOneOf3CWProxyImpl(this._value);

  final LibraryEventOneOf3 _value;

  @override
  LibraryEventOneOf3 type(LibraryEventOneOf3TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf3(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf3(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf3 call({Object? type = const $CopyWithPlaceholder()}) {
    return LibraryEventOneOf3(
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventOneOf3TypeEnum,
    );
  }
}

extension $LibraryEventOneOf3CopyWith on LibraryEventOneOf3 {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEventOneOf3.copyWith(...)` or like so:`instanceOfLibraryEventOneOf3.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventOneOf3CWProxy get copyWith =>
      _$LibraryEventOneOf3CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEventOneOf3 _$LibraryEventOneOf3FromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEventOneOf3', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['type']);
      final val = LibraryEventOneOf3(
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventOneOf3TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventOneOf3ToJson(LibraryEventOneOf3 instance) =>
    <String, dynamic>{
      'type': _$LibraryEventOneOf3TypeEnumEnumMap[instance.type]!,
    };

const _$LibraryEventOneOf3TypeEnumEnumMap = {
  LibraryEventOneOf3TypeEnum.playlistsChanged: 'playlistsChanged',
};
