// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'queue_change.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$QueueChangeCWProxy {
  QueueChange patch_(QueuePatch patch_);

  QueueChange version(int version);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueChange(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueChange(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueChange call({QueuePatch patch_, int version});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfQueueChange.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfQueueChange.copyWith.fieldName(...)`
class _$QueueChangeCWProxyImpl implements _$QueueChangeCWProxy {
  const _$QueueChangeCWProxyImpl(this._value);

  final QueueChange _value;

  @override
  QueueChange patch_(QueuePatch patch_) => this(patch_: patch_);

  @override
  QueueChange version(int version) => this(version: version);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `QueueChange(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// QueueChange(...).copyWith(id: 12, name: "My name")
  /// ````
  QueueChange call({
    Object? patch_ = const $CopyWithPlaceholder(),
    Object? version = const $CopyWithPlaceholder(),
  }) {
    return QueueChange(
      patch_: patch_ == const $CopyWithPlaceholder()
          ? _value.patch_
          // ignore: cast_nullable_to_non_nullable
          : patch_ as QueuePatch,
      version: version == const $CopyWithPlaceholder()
          ? _value.version
          // ignore: cast_nullable_to_non_nullable
          : version as int,
    );
  }
}

extension $QueueChangeCopyWith on QueueChange {
  /// Returns a callable class that can be used as follows: `instanceOfQueueChange.copyWith(...)` or like so:`instanceOfQueueChange.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$QueueChangeCWProxy get copyWith => _$QueueChangeCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QueueChange _$QueueChangeFromJson(Map<String, dynamic> json) =>
    $checkedCreate('QueueChange', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['patch', 'version']);
      final val = QueueChange(
        patch_: $checkedConvert(
          'patch',
          (v) => QueuePatch.fromJson(v as Map<String, dynamic>),
        ),
        version: $checkedConvert('version', (v) => (v as num).toInt()),
      );
      return val;
    }, fieldKeyMap: const {'patch_': 'patch'});

Map<String, dynamic> _$QueueChangeToJson(QueueChange instance) =>
    <String, dynamic>{
      'patch': instance.patch_.toJson(),
      'version': instance.version,
    };
