// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'problem.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ProblemCWProxy {
  Problem detail(String? detail);

  Problem issues(List<ProblemIssue>? issues);

  Problem retryAfterSeconds(int? retryAfterSeconds);

  Problem status(int status);

  Problem title(String title);

  Problem type(String type);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Problem(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Problem(...).copyWith(id: 12, name: "My name")
  /// ````
  Problem call({
    String? detail,
    List<ProblemIssue>? issues,
    int? retryAfterSeconds,
    int status,
    String title,
    String type,
  });
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfProblem.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfProblem.copyWith.fieldName(...)`
class _$ProblemCWProxyImpl implements _$ProblemCWProxy {
  const _$ProblemCWProxyImpl(this._value);

  final Problem _value;

  @override
  Problem detail(String? detail) => this(detail: detail);

  @override
  Problem issues(List<ProblemIssue>? issues) => this(issues: issues);

  @override
  Problem retryAfterSeconds(int? retryAfterSeconds) =>
      this(retryAfterSeconds: retryAfterSeconds);

  @override
  Problem status(int status) => this(status: status);

  @override
  Problem title(String title) => this(title: title);

  @override
  Problem type(String type) => this(type: type);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `Problem(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// Problem(...).copyWith(id: 12, name: "My name")
  /// ````
  Problem call({
    Object? detail = const $CopyWithPlaceholder(),
    Object? issues = const $CopyWithPlaceholder(),
    Object? retryAfterSeconds = const $CopyWithPlaceholder(),
    Object? status = const $CopyWithPlaceholder(),
    Object? title = const $CopyWithPlaceholder(),
    Object? type = const $CopyWithPlaceholder(),
  }) {
    return Problem(
      detail: detail == const $CopyWithPlaceholder()
          ? _value.detail
          // ignore: cast_nullable_to_non_nullable
          : detail as String?,
      issues: issues == const $CopyWithPlaceholder()
          ? _value.issues
          // ignore: cast_nullable_to_non_nullable
          : issues as List<ProblemIssue>?,
      retryAfterSeconds: retryAfterSeconds == const $CopyWithPlaceholder()
          ? _value.retryAfterSeconds
          // ignore: cast_nullable_to_non_nullable
          : retryAfterSeconds as int?,
      status: status == const $CopyWithPlaceholder()
          ? _value.status
          // ignore: cast_nullable_to_non_nullable
          : status as int,
      title: title == const $CopyWithPlaceholder()
          ? _value.title
          // ignore: cast_nullable_to_non_nullable
          : title as String,
      type: type == const $CopyWithPlaceholder()
          ? _value.type
          // ignore: cast_nullable_to_non_nullable
          : type as String,
    );
  }
}

extension $ProblemCopyWith on Problem {
  /// Returns a callable class that can be used as follows: `instanceOfProblem.copyWith(...)` or like so:`instanceOfProblem.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ProblemCWProxy get copyWith => _$ProblemCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Problem _$ProblemFromJson(Map<String, dynamic> json) =>
    $checkedCreate('Problem', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['status', 'title', 'type']);
      final val = Problem(
        detail: $checkedConvert('detail', (v) => v as String?),
        issues: $checkedConvert(
          'issues',
          (v) => (v as List<dynamic>?)
              ?.map((e) => ProblemIssue.fromJson(e as Map<String, dynamic>))
              .toList(),
        ),
        retryAfterSeconds: $checkedConvert(
          'retryAfterSeconds',
          (v) => (v as num?)?.toInt(),
        ),
        status: $checkedConvert('status', (v) => (v as num).toInt()),
        title: $checkedConvert('title', (v) => v as String),
        type: $checkedConvert('type', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$ProblemToJson(Problem instance) => <String, dynamic>{
  'detail': ?instance.detail,
  'issues': ?instance.issues?.map((e) => e.toJson()).toList(),
  'retryAfterSeconds': ?instance.retryAfterSeconds,
  'status': instance.status,
  'title': instance.title,
  'type': instance.type,
};
