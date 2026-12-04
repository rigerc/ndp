// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'capabilities.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$CapabilitiesCWProxy {
  Capabilities apiVersion(int apiVersion);

  Capabilities appVersion(String appVersion);

  Capabilities desktop(DesktopInfo desktop);

  Capabilities features(Features features);

  Capabilities scopes(List<String> scopes);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Capabilities(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Capabilities(...).copyWith(id: 12, name: "My name")
  /// ````
  Capabilities call({
    int apiVersion,
    String appVersion,
    DesktopInfo desktop,
    Features features,
    List<String> scopes,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfCapabilities.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfCapabilities.copyWith.fieldName(...)`
class _$CapabilitiesCWProxyImpl implements _$CapabilitiesCWProxy {
  const _$CapabilitiesCWProxyImpl(this._value);

  final Capabilities _value;

  @override
  Capabilities apiVersion(int apiVersion) => this(apiVersion: apiVersion);

  @override
  Capabilities appVersion(String appVersion) => this(appVersion: appVersion);

  @override
  Capabilities desktop(DesktopInfo desktop) => this(desktop: desktop);

  @override
  Capabilities features(Features features) => this(features: features);

  @override
  Capabilities scopes(List<String> scopes) => this(scopes: scopes);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Capabilities(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Capabilities(...).copyWith(id: 12, name: "My name")
  /// ````
  Capabilities call({
    Object? apiVersion = const $CopyWithPlaceholder(),
    Object? appVersion = const $CopyWithPlaceholder(),
    Object? desktop = const $CopyWithPlaceholder(),
    Object? features = const $CopyWithPlaceholder(),
    Object? scopes = const $CopyWithPlaceholder(),
  }) {
    return Capabilities(
      apiVersion: apiVersion == const $CopyWithPlaceholder()
          ? _value.apiVersion
          // ignore: cast_nullable_to_non_nullable
          : apiVersion as int,
      appVersion: appVersion == const $CopyWithPlaceholder()
          ? _value.appVersion
          // ignore: cast_nullable_to_non_nullable
          : appVersion as String,
      desktop: desktop == const $CopyWithPlaceholder()
          ? _value.desktop
          // ignore: cast_nullable_to_non_nullable
          : desktop as DesktopInfo,
      features: features == const $CopyWithPlaceholder()
          ? _value.features
          // ignore: cast_nullable_to_non_nullable
          : features as Features,
      scopes: scopes == const $CopyWithPlaceholder()
          ? _value.scopes
          // ignore: cast_nullable_to_non_nullable
          : scopes as List<String>,
    );
  }
}

extension $CapabilitiesCopyWith on Capabilities {
  /// Returns a callable class that can be used as follows: `instanceOfCapabilities.copyWith(...)` or like so:`instanceOfCapabilities.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$CapabilitiesCWProxy get copyWith => _$CapabilitiesCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Capabilities _$CapabilitiesFromJson(Map<String, dynamic> json) =>
    $checkedCreate('Capabilities', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'apiVersion',
          'appVersion',
          'desktop',
          'features',
          'scopes',
        ],
      );
      final val = Capabilities(
        apiVersion: $checkedConvert('apiVersion', (v) => (v as num).toInt()),
        appVersion: $checkedConvert('appVersion', (v) => v as String),
        desktop: $checkedConvert(
          'desktop',
          (v) => DesktopInfo.fromJson(v as Map<String, dynamic>),
        ),
        features: $checkedConvert(
          'features',
          (v) => Features.fromJson(v as Map<String, dynamic>),
        ),
        scopes: $checkedConvert(
          'scopes',
          (v) => (v as List<dynamic>).map((e) => e as String).toList(),
        ),
      );
      return val;
    });

Map<String, dynamic> _$CapabilitiesToJson(Capabilities instance) =>
    <String, dynamic>{
      'apiVersion': instance.apiVersion,
      'appVersion': instance.appVersion,
      'desktop': instance.desktop.toJson(),
      'features': instance.features.toJson(),
      'scopes': instance.scopes,
    };
