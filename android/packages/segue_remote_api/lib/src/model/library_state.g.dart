// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'library_state.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$LibraryStateCWProxy {
  LibraryState counts(CountsInfo counts);

  LibraryState error(String? error);

  LibraryState filter(List<int>? filter);

  LibraryState lastSynced(String? lastSynced);

  LibraryState libraries(List<LibraryInfo> libraries);

  LibraryState outboxPending(int outboxPending);

  LibraryState sync_(SyncStatus sync_);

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
    String? lastSynced,
    List<LibraryInfo> libraries,
    int outboxPending,
    SyncStatus sync_,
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
  LibraryState lastSynced(String? lastSynced) => this(lastSynced: lastSynced);

  @override
  LibraryState libraries(List<LibraryInfo> libraries) =>
      this(libraries: libraries);

  @override
  LibraryState outboxPending(int outboxPending) =>
      this(outboxPending: outboxPending);

  @override
  LibraryState sync_(SyncStatus sync_) => this(sync_: sync_);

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
    Object? lastSynced = const $CopyWithPlaceholder(),
    Object? libraries = const $CopyWithPlaceholder(),
    Object? outboxPending = const $CopyWithPlaceholder(),
    Object? sync_ = const $CopyWithPlaceholder(),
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
      lastSynced: lastSynced == const $CopyWithPlaceholder()
          ? _value.lastSynced
          // ignore: cast_nullable_to_non_nullable
          : lastSynced as String?,
      libraries: libraries == const $CopyWithPlaceholder()
          ? _value.libraries
          // ignore: cast_nullable_to_non_nullable
          : libraries as List<LibraryInfo>,
      outboxPending: outboxPending == const $CopyWithPlaceholder()
          ? _value.outboxPending
          // ignore: cast_nullable_to_non_nullable
          : outboxPending as int,
      sync_: sync_ == const $CopyWithPlaceholder()
          ? _value.sync_
          // ignore: cast_nullable_to_non_nullable
          : sync_ as SyncStatus,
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
      $checkKeys(
        json,
        requiredKeys: const ['counts', 'libraries', 'outboxPending', 'sync'],
      );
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
        lastSynced: $checkedConvert('lastSynced', (v) => v as String?),
        libraries: $checkedConvert(
          'libraries',
          (v) => (v as List<dynamic>)
              .map((e) => LibraryInfo.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        outboxPending: $checkedConvert(
          'outboxPending',
          (v) => (v as num).toInt(),
        ),
        sync_: $checkedConvert(
          'sync',
          (v) => SyncStatus.fromJson(v as Map<String, dynamic>),
        ),
      );
      return val;
    }, fieldKeyMap: const {'sync_': 'sync'});

Map<String, dynamic> _$LibraryStateToJson(LibraryState instance) =>
    <String, dynamic>{
      'counts': instance.counts.toJson(),
      'error': ?instance.error,
      'filter': ?instance.filter,
      'lastSynced': ?instance.lastSynced,
      'libraries': instance.libraries.map((e) => e.toJson()).toList(),
      'outboxPending': instance.outboxPending,
      'sync': instance.sync_.toJson(),
    };
