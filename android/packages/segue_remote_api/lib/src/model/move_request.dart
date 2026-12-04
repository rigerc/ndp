//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'move_request.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class MoveRequest {
  /// Returns a new [MoveRequest] instance.
  MoveRequest({required this.from, required this.to});

  /// Where the entry is.
  // minimum: 0
  @JsonKey(name: r'from', required: true, includeIfNull: false)
  final int from;

  /// Where it should end up.
  // minimum: 0
  @JsonKey(name: r'to', required: true, includeIfNull: false)
  final int to;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is MoveRequest && other.from == from && other.to == to;

  @override
  int get hashCode => from.hashCode + to.hashCode;

  factory MoveRequest.fromJson(Map<String, dynamic> json) =>
      _$MoveRequestFromJson(json);

  Map<String, dynamic> toJson() => _$MoveRequestToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
