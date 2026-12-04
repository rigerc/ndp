// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_state.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryStateCWProxy {
  LibraryState counts(CountsInfo counts);

  LibraryState error(String? error);

  LibraryState filter(List<int>? filter);

  LibraryState libraries(List<LibraryInfo> libraries);

  LibraryState load(LoadStatus load);

  LibraryState loadedAt(String? loadedAt);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryState(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryState(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryState call({
    CountsInfo counts,
    String? error,
    List<int>? filter,
    List<LibraryInfo> libraries,
    LoadStatus load,
    String? loadedAt,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfLibraryState.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfLibraryState.copyWith.fieldName(...)`
class _$LibraryStateCWProxyImpl implements _$LibraryStateCWProxy {
  const _$LibraryStateCWProxyImpl(this._value);

  final LibraryState _value;

  @override
  LibraryState counts(CountsInfo counts) => this(counts: counts);

  @override
  LibraryState error(String? error) => this(error: error);

  @override
  LibraryState filter(List<int>? filter) => this(filter: filter);

  @override
  LibraryState libraries(List<LibraryInfo> libraries) =>
      this(libraries: libraries);

  @override
  LibraryState load(LoadStatus load) => this(load: load);

  @override
  LibraryState loadedAt(String? loadedAt) => this(loadedAt: loadedAt);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `LibraryState(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// LibraryState(...).copyWith(id: 12, name: "My name")
  /// ````
  LibraryState call({
    Object? counts = const $CopyWithPlaceholder(),
    Object? error = const $CopyWithPlaceholder(),
    Object? filter = const $CopyWithPlaceholder(),
    Object? libraries = const $CopyWithPlaceholder(),
    Object? load = const $CopyWithPlaceholder(),
    Object? loadedAt = const $CopyWithPlaceholder(),
  }) {
    return LibraryState(
      counts: counts == const $CopyWithPlaceholder()
          ? _value.counts
          // ignore: cast_nullable_to_non_nullable
          : counts as CountsInfo,
      error: error == const $CopyWithPlaceholder()
          ? _value.error
          // ignore: cast_nullable_to_non_nullable
          : error as String?,
      filter: filter == const $CopyWithPlaceholder()
          ? _value.filter
          // ignore: cast_nullable_to_non_nullable
          : filter as List<int>?,
      libraries: libraries == const $CopyWithPlaceholder()
          ? _value.libraries
          // ignore: cast_nullable_to_non_nullable
          : libraries as List<LibraryInfo>,
      load: load == const $CopyWithPlaceholder()
          ? _value.load
          // ignore: cast_nullable_to_non_nullable
          : load as LoadStatus,
      loadedAt: loadedAt == const $CopyWithPlaceholder()
          ? _value.loadedAt
          // ignore: cast_nullable_to_non_nullable
          : loadedAt as String?,
    );
  }
}

extension $LibraryStateCopyWith on LibraryState {
  /// Returns a callable class that can be used as follows: `instanceOfLibraryState.copyWith(...)` or like so:`instanceOfLibraryState.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$LibraryStateCWProxy get copyWith => _$LibraryStateCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LibraryState _$LibraryStateFromJson(Map<String, dynamic> json) =>
    $checkedCreate('LibraryState', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['counts', 'libraries', 'load']);
      final val = LibraryState(
        counts: $checkedConvert(
          'counts',
          (v) => CountsInfo.fromJson(v as Map<String, dynamic>),
        ),
        error: $checkedConvert('error', (v) => v as String?),
        filter: $checkedConvert(
          'filter',
          (v) => (v as List<dynamic>?)?.map((e) => (e as num).toInt()).toList(),
        ),
        libraries: $checkedConvert(
          'libraries',
          (v) => (v as List<dynamic>)
              .map((e) => LibraryInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        load: $checkedConvert(
          'load',
          (v) => LoadStatus.fromJson(v as Map<String, dynamic>),
        ),
        loadedAt: $checkedConvert('loadedAt', (v) => v as String?),
      );
      return val;
    });

Map<String, dynamic> _$LibraryStateToJson(LibraryState instance) =>
    <String, dynamic>{
      'counts': instance.counts.toJson(),
      'error': ?instance.error,
      'filter': ?instance.filter,
      'libraries': instance.libraries.map((e) => e.toJson()).toList(),
      'load': instance.load.toJson(),
      'loadedAt': ?instance.loadedAt,
    };
