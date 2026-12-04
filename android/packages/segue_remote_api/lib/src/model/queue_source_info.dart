//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:segue_remote_api/src/model/source_kind.dart';
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'queue_source_info.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class QueueSourceInfo {
  /// Returns a new [QueueSourceInfo] instance.
  QueueSourceInfo({this.id, required this.kind, this.name});

  /// Its id, when it has one.
  @JsonKey(name: r'id', required: false, includeIfNull: false)
  final String? id;

  /// The kind of source.
  @JsonKey(name: r'kind', required: true, includeIfNull: false)
  final SourceKind kind;

  /// Its display name, when known.
  @JsonKey(name: r'name', required: false, includeIfNull: false)
  final String? name;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is QueueSourceInfo &&
          other.id == id &&
          other.kind == kind &&
          other.name == name;

  @override
  int get hashCode =>
      (id == null ? 0 : id.hashCode) +
      kind.hashCode +
      (name == null ? 0 : name.hashCode);

  factory QueueSourceInfo.fromJson(Map<String, dynamic> json) =>
      _$QueueSourceInfoFromJson(json);

  Map<String, dynamic> toJson() => _$QueueSourceInfoToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
