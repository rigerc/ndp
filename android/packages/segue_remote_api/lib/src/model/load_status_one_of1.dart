//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'load_status_one_of1.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LoadStatusOneOf1 {
  /// Returns a new [LoadStatusOneOf1] instance.
  LoadStatusOneOf1({
    required this.done,

    required this.phase,

    required this.status,

    this.total,
  });

  /// Items done in this phase.
  // minimum: 0
  @JsonKey(name: r'done', required: true, includeIfNull: false)
  final int done;

  /// Phase name: `libraries`, `artists`, `albums`, `songs`, `playlists`, `totals`.
  @JsonKey(name: r'phase', required: true, includeIfNull: false)
  final String phase;

  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final LoadStatusOneOf1StatusEnum status;

  /// Items expected, when known.
  // minimum: 0
  @JsonKey(name: r'total', required: false, includeIfNull: false)
  final int? total;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LoadStatusOneOf1 &&
          other.done == done &&
          other.phase == phase &&
          other.status == status &&
          other.total == total;

  @override
  int get hashCode =>
      done.hashCode +
      phase.hashCode +
      status.hashCode +
      (total == null ? 0 : total.hashCode);

  factory LoadStatusOneOf1.fromJson(Map<String, dynamic> json) =>
      _$LoadStatusOneOf1FromJson(json);

  Map<String, dynamic> toJson() => _$LoadStatusOneOf1ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LoadStatusOneOf1StatusEnum {
  @JsonValue(r'loading')
  loading(r'loading');

  const LoadStatusOneOf1StatusEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
