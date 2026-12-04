// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'rating_request.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$RatingRequestCWProxy {
  RatingRequest rating(int rating);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `RatingRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// RatingRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  RatingRequest call({int rating});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfRatingRequest.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfRatingRequest.copyWith.fieldName(...)`
class _$RatingRequestCWProxyImpl implements _$RatingRequestCWProxy {
  const _$RatingRequestCWProxyImpl(this._value);

  final RatingRequest _value;

  @override
  RatingRequest rating(int rating) => this(rating: rating);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `RatingRequest(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// RatingRequest(...).copyWith(id: 12, name: "My name")
  /// ````
  RatingRequest call({Object? rating = const $CopyWithPlaceholder()}) {
    return RatingRequest(
      rating: rating == const $CopyWithPlaceholder()
          ? _value.rating
          // ignore: cast_nullable_to_non_nullable
          : rating as int,
    );
  }
}

extension $RatingRequestCopyWith on RatingRequest {
  /// Returns a callable class that can be used as follows: `instanceOfRatingRequest.copyWith(...)` or like so:`instanceOfRatingRequest.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$RatingRequestCWProxy get copyWith => _$RatingRequestCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RatingRequest _$RatingRequestFromJson(Map<String, dynamic> json) =>
    $checkedCreate('RatingRequest', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['rating']);
      final val = RatingRequest(
        rating: $checkedConvert('rating', (v) => (v as num).toInt()),
      );
      return val;
    });

Map<String, dynamic> _$RatingRequestToJson(RatingRequest instance) =>
    <String, dynamic>{'rating': instance.rating};
