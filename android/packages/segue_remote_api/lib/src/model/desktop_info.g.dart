// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'desktop_info.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$DesktopInfoCWProxy {
  DesktopInfo id(String id);

  DesktopInfo name(String name);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `DesktopInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// DesktopInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  DesktopInfo call({String id, String name});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfDesktopInfo.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfDesktopInfo.copyWith.fieldName(...)`
class _$DesktopInfoCWProxyImpl implements _$DesktopInfoCWProxy {
  const _$DesktopInfoCWProxyImpl(this._value);

  final DesktopInfo _value;

  @override
  DesktopInfo id(String id) => this(id: id);

  @override
  DesktopInfo name(String name) => this(name: name);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `DesktopInfo(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// DesktopInfo(...).copyWith(id: 12, name: "My name")
  /// ````
  DesktopInfo call({
    Object? id = const $CopyWithPlaceholder(),
    Object? name = const $CopyWithPlaceholder(),
  }) {
    return DesktopInfo(
      id: id == const $CopyWithPlaceholder()
          ? _value.id
          // ignore: cast_nullable_to_non_nullable
          : id as String,
      name: name == const $CopyWithPlaceholder()
          ? _value.name
          // ignore: cast_nullable_to_non_nullable
          : name as String,
    );
  }
}

extension $DesktopInfoCopyWith on DesktopInfo {
  /// Returns a callable class that can be used as follows: `instanceOfDesktopInfo.copyWith(...)` or like so:`instanceOfDesktopInfo.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$DesktopInfoCWProxy get copyWith => _$DesktopInfoCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DesktopInfo _$DesktopInfoFromJson(Map<String, dynamic> json) =>
    $checkedCreate('DesktopInfo', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['id', 'name']);
      final val = DesktopInfo(
        id: $checkedConvert('id', (v) => v as String),
        name: $checkedConvert('name', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$DesktopInfoToJson(DesktopInfo instance) =>
    <String, dynamic>{'id': instance.id, 'name': instance.name};
