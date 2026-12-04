// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event_one_of5.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventOneOf5CWProxy {
  LibraryEventOneOf5 type(LibraryEventOneOf5TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf5(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf5(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf5 call({LibraryEventOneOf5TypeEnum type});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEventOneOf5.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEventOneOf5.copyWith.fieldName(...)`
class _$LibraryEventOneOf5CWProxyImpl implements _$LibraryEventOneOf5CWProxy {
  const _$LibraryEventOneOf5CWProxyImpl(this._value);

  final LibraryEventOneOf5 _value;

  @override
  LibraryEventOneOf5 type(LibraryEventOneOf5TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf5(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf5(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf5 call({Object? type = const $CopyWithPlaceholder()}) {
    return LibraryEventOneOf5(
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventOneOf5TypeEnum,
    );
  }
}

extension $LibraryEventOneOf5CopyWith on LibraryEventOneOf5 {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEventOneOf5.copyWith(...)` or like so:`instanceOfLibraryEventOneOf5.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventOneOf5CWProxy get copyWith =>
      _$LibraryEventOneOf5CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEventOneOf5 _$LibraryEventOneOf5FromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEventOneOf5', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['type']);
      final val = LibraryEventOneOf5(
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventOneOf5TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventOneOf5ToJson(LibraryEventOneOf5 instance) =>
    <String, dynamic>{
      'type': _$LibraryEventOneOf5TypeEnumEnumMap[instance.type]!,
    };

const _$LibraryEventOneOf5TypeEnumEnumMap = {
  LibraryEventOneOf5TypeEnum.filterChanged: 'filterChanged',
};
