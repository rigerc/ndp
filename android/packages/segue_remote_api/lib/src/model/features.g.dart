// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'features.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$FeaturesCWProxy {
  Features artwork(bool artwork);

  Features events(bool events);

  Features lyrics(bool lyrics);

  Features outputs(bool outputs);

  Features smartPlaylistEditing(bool smartPlaylistEditing);

  Features smartPlaylistsReadOnly(bool smartPlaylistsReadOnly);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Features(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Features(...).copyWith(id: 12, name: "My name")
  /// ````
  Features call({
    bool artwork,
    bool events,
    bool lyrics,
    bool outputs,
    bool smartPlaylistEditing,
    bool smartPlaylistsReadOnly,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfFeatures.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfFeatures.copyWith.fieldName(...)`
class _$FeaturesCWProxyImpl implements _$FeaturesCWProxy {
  const _$FeaturesCWProxyImpl(this._value);

  final Features _value;

  @override
  Features artwork(bool artwork) => this(artwork: artwork);

  @override
  Features events(bool events) => this(events: events);

  @override
  Features lyrics(bool lyrics) => this(lyrics: lyrics);

  @override
  Features outputs(bool outputs) => this(outputs: outputs);

  @override
  Features smartPlaylistEditing(bool smartPlaylistEditing) =>
      this(smartPlaylistEditing: smartPlaylistEditing);

  @override
  Features smartPlaylistsReadOnly(bool smartPlaylistsReadOnly) =>
      this(smartPlaylistsReadOnly: smartPlaylistsReadOnly);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Features(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Features(...).copyWith(id: 12, name: "My name")
  /// ````
  Features call({
    Object? artwork = const $CopyWithPlaceholder(),
    Object? events = const $CopyWithPlaceholder(),
    Object? lyrics = const $CopyWithPlaceholder(),
    Object? outputs = const $CopyWithPlaceholder(),
    Object? smartPlaylistEditing = const $CopyWithPlaceholder(),
    Object? smartPlaylistsReadOnly = const $CopyWithPlaceholder(),
  }) {
    return Features(
      artwork: artwork == const $CopyWithPlaceholder()
          ? _value.artwork
          // ignore: cast_nullable_to_non_nullable
          : artwork as bool,
      events: events == const $CopyWithPlaceholder()
          ? _value.events
          // ignore: cast_nullable_to_non_nullable
          : events as bool,
      lyrics: lyrics == const $CopyWithPlaceholder()
          ? _value.lyrics
          // ignore: cast_nullable_to_non_nullable
          : lyrics as bool,
      outputs: outputs == const $CopyWithPlaceholder()
          ? _value.outputs
          // ignore: cast_nullable_to_non_nullable
          : outputs as bool,
      smartPlaylistEditing: smartPlaylistEditing == const $CopyWithPlaceholder()
          ? _value.smartPlaylistEditing
          // ignore: cast_nullable_to_non_nullable
          : smartPlaylistEditing as bool,
      smartPlaylistsReadOnly:
          smartPlaylistsReadOnly == const $CopyWithPlaceholder()
          ? _value.smartPlaylistsReadOnly
          // ignore: cast_nullable_to_non_nullable
          : smartPlaylistsReadOnly as bool,
    );
  }
}

extension $FeaturesCopyWith on Features {
  /// Returns a callable class that can be used as follows: `instanceOfFeatures.copyWith(...)` or like so:`instanceOfFeatures.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$FeaturesCWProxy get copyWith => _$FeaturesCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Features _$FeaturesFromJson(Map<String, dynamic> json) =>
    $checkedCreate('Features', json, ($checkedConvert) {
      $checkKeys(
        json,
        requiredKeys: const [
          'artwork',
          'events',
          'lyrics',
          'outputs',
          'smartPlaylistEditing',
          'smartPlaylistsReadOnly',
        ],
      );
      final val = Features(
        artwork: $checkedConvert('artwork', (v) => v as bool),
        events: $checkedConvert('events', (v) => v as bool),
        lyrics: $checkedConvert('lyrics', (v) => v as bool),
        outputs: $checkedConvert('outputs', (v) => v as bool),
        smartPlaylistEditing: $checkedConvert(
          'smartPlaylistEditing',
          (v) => v as bool,
        ),
        smartPlaylistsReadOnly: $checkedConvert(
          'smartPlaylistsReadOnly',
          (v) => v as bool,
        ),
      );
      return val;
    });

Map<String, dynamic> _$FeaturesToJson(Features instance) => <String, dynamic>{
  'artwork': instance.artwork,
  'events': instance.events,
  'lyrics': instance.lyrics,
  'outputs': instance.outputs,
  'smartPlaylistEditing': instance.smartPlaylistEditing,
  'smartPlaylistsReadOnly': instance.smartPlaylistsReadOnly,
};
