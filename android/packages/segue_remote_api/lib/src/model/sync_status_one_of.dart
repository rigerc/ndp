//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'sync_status_one_of.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class SyncStatusOneOf {
  /// Returns a new [SyncStatusOneOf] instance.
  SyncStatusOneOf({required this.status});

  @JsonKey(name: r'status', required: true, includeIfNull: false)
  final SyncStatusOneOfStatusEnum status;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SyncStatusOneOf && other.status == status;

  @override
  int get hashCode => status.hashCode;

  factory SyncStatusOneOf.fromJson(Map<String, dynamic> json) =>
      _$SyncStatusOneOfFromJson(json);

  Map<String, dynamic> toJson() => _$SyncStatusOneOfToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum SyncStatusOneOfStatusEnum {
  @JsonValue(r'idle')
  idle(r'idle');

  const SyncStatusOneOfStatusEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
