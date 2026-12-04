// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event_one_of.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventOneOfCWProxy {
  LibraryEventOneOf type(LibraryEventOneOfTypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf call({LibraryEventOneOfTypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEventOneOf.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEventOneOf.copyWith.fieldName(...)`
class _$LibraryEventOneOfCWProxyImpl implements _$LibraryEventOneOfCWProxy {
  const _$LibraryEventOneOfCWProxyImpl(this._value);

  final LibraryEventOneOf _value;

  @override
  LibraryEventOneOf type(LibraryEventOneOfTypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf call({Object? type = const $CopyWithPlaceholder()}) {
    return LibraryEventOneOf(
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventOneOfTypeEnum,
    );
  }
}

extension $LibraryEventOneOfCopyWith on LibraryEventOneOf {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEventOneOf.copyWith(...)` or like so:`instanceOfLibraryEventOneOf.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventOneOfCWProxy get copyWith =>
      _$LibraryEventOneOfCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEventOneOf _$LibraryEventOneOfFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEventOneOf', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['type']);
      final val = LibraryEventOneOf(
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventOneOfTypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventOneOfToJson(LibraryEventOneOf instance) =>
    <String, dynamic>{
      'type': _$LibraryEventOneOfTypeEnumEnumMap[instance.type]!,
    };

const _$LibraryEventOneOfTypeEnumEnumMap = {
  LibraryEventOneOfTypeEnum.loadStarted: 'loadStarted',
};
