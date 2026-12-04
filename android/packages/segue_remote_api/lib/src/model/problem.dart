//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/problem_issue.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'problem.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class Problem {
  /// Returns a new [Problem] instance.
  Problem({
    this.detail,

    this.issues,

    this.retryAfterSeconds,

    required this.status,

    required this.title,

    required this.type,
  });

  /// Details about this occurrence, for logs and developers.
  @JsonKey(name: r'detail', required: false, includeIfNull: false)
  final String? detail;

  /// For smart playlist rules that fail validation: every problem found, with the place in the rules and a sentence for the user. Absent for other problems.
  @JsonKey(name: r'issues', required: false, includeIfNull: false)
  final List<ProblemIssue>? issues;

  /// For rate limiting (429): seconds until the next attempt may succeed.
  // minimum: 0
  @JsonKey(name: r'retryAfterSeconds', required: false, includeIfNull: false)
  final int? retryAfterSeconds;

  /// The HTTP status code.
  // minimum: 0
  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final int status;

  /// A short, stable, human-readable summary.
  @JsonKey(name: r'title', required: true, includeIfNull: false)
  final String title;

  /// A URI naming the kind of problem, such as `urn:segue:problem:notFound`. Open: clients ignore unknown values and fall back to `status`.
  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final String type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is Problem &&
          other.detail == detail &&
          other.issues == issues &&
          other.retryAfterSeconds == retryAfterSeconds &&
          other.status == status &&
          other.title == title &&
          other.type == type;

  @override
  int get hashCode =>
      (detail == null ? 0 : detail.hashCode) +
      (issues == null ? 0 : issues.hashCode) +
      (retryAfterSeconds == null ? 0 : retryAfterSeconds.hashCode) +
      status.hashCode +
      title.hashCode +
      type.hashCode;

  factory Problem.fromJson(Map<String, dynamic> json) =>
      _$ProblemFromJson(json);

  Map<String, dynamic> toJson() => _$ProblemToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
