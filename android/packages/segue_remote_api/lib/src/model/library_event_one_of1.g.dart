// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_event_one_of1.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryEventOneOf1CWProxy {
  LibraryEventOneOf1 done(int done);

  LibraryEventOneOf1 phase(String phase);

  LibraryEventOneOf1 total(int? total);

  LibraryEventOneOf1 type(LibraryEventOneOf1TypeEnum type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf1 call({
    int done,
    String phase,
    int? total,
    LibraryEventOneOf1TypeEnum type,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryEventOneOf1.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryEventOneOf1.copyWith.fieldName(...)`
class _$LibraryEventOneOf1CWProxyImpl implements _$LibraryEventOneOf1CWProxy {
  const _$LibraryEventOneOf1CWProxyImpl(this._value);

  final LibraryEventOneOf1 _value;

  @override
  LibraryEventOneOf1 done(int done) => this(done: done);

  @override
  LibraryEventOneOf1 phase(String phase) => this(phase: phase);

  @override
  LibraryEventOneOf1 total(int? total) => this(total: total);

  @override
  LibraryEventOneOf1 type(LibraryEventOneOf1TypeEnum type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryEventOneOf1(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryEventOneOf1(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryEventOneOf1 call({
    Object? done = const $CopyWithPlaceholder(),
    Object? phase = const $CopyWithPlaceholder(),
    Object? total = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return LibraryEventOneOf1(
      done: done == const $CopyWithPlaceholder()
          ? _value.done
          // ignore: cast_nullable_to_non_nullable
          : done as int,
      phase: phase == const $CopyWithPlaceholder()
          ? _value.phase
          // ignore: cast_nullable_to_non_nullable
          : phase as String,
      total: total == const $CopyWithPlaceholder()
          ? _value.total
          // ignore: cast_nullable_to_non_nullable
          : total as int?,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as LibraryEventOneOf1TypeEnum,
    );
  }
}

extension $LibraryEventOneOf1CopyWith on LibraryEventOneOf1 {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryEventOneOf1.copyWith(...)` or like so:`instanceOfLibraryEventOneOf1.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryEventOneOf1CWProxy get copyWith =>
      _$LibraryEventOneOf1CWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryEventOneOf1 _$LibraryEventOneOf1FromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryEventOneOf1', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['done', 'phase', 'type']);
      final val = LibraryEventOneOf1(
        done: $checkedConvert('done', (v) => (v as num).toInt()),
        phase: $checkedConvert('phase', (v) => v as String),
        total: $checkedConvert('total', (v) => (v as num?)?.toInt()),
        type: $checkedConvert(
          'type',
          (v) => $enumDecode(_$LibraryEventOneOf1TypeEnumEnumMap, v),
        ),
      );
      return val;
    });

Map<String, dynamic> _$LibraryEventOneOf1ToJson(LibraryEventOneOf1 instance) =>
    <String, dynamic>{
      'done': instance.done,
      'phase': instance.phase,
      'total': ?instance.total,
      'type': _$LibraryEventOneOf1TypeEnumEnumMap[instance.type]!,
    };

const _$LibraryEventOneOf1TypeEnumEnumMap = {
  LibraryEventOneOf1TypeEnum.loadProgress: 'loadProgress',
};
