//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/load_status_one_of.dart';
import 'package:segue_remote_api/src/model/load_status_one_of1.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'load_status.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LoadStatus {
  /// Returns a new [LoadStatus] instance.
  LoadStatus({
    required this.status,

    required this.done,

    required this.phase,

    this.total,
  });

  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final LoadStatusStatusEnum status;

  /// Items done in this phase.
  // minimum: 0
  @JsonKey(name: r'done', required: true, includeIfNull: false)
  final int done;

  /// Phase name: `libraries`, `artists`, `albums`, `songs`, `playlists`, `totals`.
  @JsonKey(name: r'phase', required: true, includeIfNull: false)
  final String phase;

  /// Items expected, when known.
  // minimum: 0
  @JsonKey(name: r'total', required: false, includeIfNull: false)
  final int? total;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LoadStatus &&
          other.status == status &&
          other.done == done &&
          other.phase == phase &&
          other.total == total;

  @override
  int get hashCode =>
      status.hashCode + done.hashCode + phase.hashCode + total.hashCode;

  factory LoadStatus.fromJson(Map<String, dynamic> json) =>
      _$LoadStatusFromJson(json);

  Map<String, dynamic> toJson() => _$LoadStatusToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LoadStatusStatusEnum {
  @JsonValue(r'loading')
  loading(r'loading');

  const LoadStatusStatusEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
