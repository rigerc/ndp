// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'problem_issue.dart';

// **************************************************************************
// CopyWithGenerator
// **************************************************************************

abstract class _$ProblemIssueCWProxy {
  ProblemIssue message(String message);

  ProblemIssue path(String path);

  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ProblemIssue(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ProblemIssue(...).copyWith(id: 12, name: "My name")
  /// ````
  ProblemIssue call({String message, String path});
}

/// Proxy class for `copyWith` functionality. This is a callable class and can be used as follows: `instanceOfProblemIssue.copyWith(...)`. Additionally contains functions for specific fields e.g. `instanceOfProblemIssue.copyWith.fieldName(...)`
class _$ProblemIssueCWProxyImpl implements _$ProblemIssueCWProxy {
  const _$ProblemIssueCWProxyImpl(this._value);

  final ProblemIssue _value;

  @override
  ProblemIssue message(String message) => this(message: message);

  @override
  ProblemIssue path(String path) => this(path: path);

  @override
  /// This function **does support** nullification of nullable fields. All `null` values passed to `non-nullable` fields will be ignored. You can also use `ProblemIssue(...).copyWith.fieldName(...)` to override fields one at a time with nullification support.
  ///
  /// Usage
  /// ```dart
  /// ProblemIssue(...).copyWith(id: 12, name: "My name")
  /// ````
  ProblemIssue call({
    Object? message = const $CopyWithPlaceholder(),
    Object? path = const $CopyWithPlaceholder(),
  }) {
    return ProblemIssue(
      message: message == const $CopyWithPlaceholder()
          ? _value.message
          // ignore: cast_nullable_to_non_nullable
          : message as String,
      path: path == const $CopyWithPlaceholder()
          ? _value.path
          // ignore: cast_nullable_to_non_nullable
          : path as String,
    );
  }
}

extension $ProblemIssueCopyWith on ProblemIssue {
  /// Returns a callable class that can be used as follows: `instanceOfProblemIssue.copyWith(...)` or like so:`instanceOfProblemIssue.copyWith.fieldName(...)`.
  // ignore: library_private_types_in_public_api
  _$ProblemIssueCWProxy get copyWith => _$ProblemIssueCWProxyImpl(this);
}

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProblemIssue _$ProblemIssueFromJson(Map<String, dynamic> json) =>
    $checkedCreate('ProblemIssue', json, ($checkedConvert) {
      $checkKeys(json, requiredKeys: const ['message', 'path']);
      final val = ProblemIssue(
        message: $checkedConvert('message', (v) => v as String),
        path: $checkedConvert('path', (v) => v as String),
      );
      return val;
    });

Map<String, dynamic> _$ProblemIssueToJson(ProblemIssue instance) =>
    <String, dynamic>{'message': instance.message, 'path': instance.path};
