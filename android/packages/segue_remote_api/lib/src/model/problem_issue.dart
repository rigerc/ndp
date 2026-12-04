//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'problem_issue.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class ProblemIssue {
  /// Returns a new [ProblemIssue] instance.
  ProblemIssue({required this.message, required this.path});

  /// What is wrong, in a sentence for the user.
  @JsonKey(name: r'message', required: true, includeIfNull: false)
  final String message;

  /// Where it is, such as `all[1].any[0]` or `limitPercent`.
  @JsonKey(name: r'path', required: true, includeIfNull: false)
  final String path;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ProblemIssue && other.message == message && other.path == path;

  @override
  int get hashCode => message.hashCode + path.hashCode;

  factory ProblemIssue.fromJson(Map<String, dynamic> json) =>
      _$ProblemIssueFromJson(json);

  Map<String, dynamic> toJson() => _$ProblemIssueToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
