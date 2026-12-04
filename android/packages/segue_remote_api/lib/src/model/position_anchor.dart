//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'position_anchor.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class PositionAnchor {
  /// Returns a new [PositionAnchor] instance.
  PositionAnchor({
    required this.atUnixMs,

    required this.positionMs,

    required this.rate,
  });

  /// The desktop's wall clock at that moment, Unix milliseconds.
  // minimum: 0
  @JsonKey(name: r'atUnixMs', required: true, includeIfNull: false)
  final int atUnixMs;

  /// Position in the current track at `atUnixMs`, in milliseconds.
  // minimum: 0
  @JsonKey(name: r'positionMs', required: true, includeIfNull: false)
  final int positionMs;

  /// `1.0` while playing, `0.0` otherwise.
  @JsonKey(name: r'rate', required: true, includeIfNull: false)
  final double rate;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PositionAnchor &&
          other.atUnixMs == atUnixMs &&
          other.positionMs == positionMs &&
          other.rate == rate;

  @override
  int get hashCode => atUnixMs.hashCode + positionMs.hashCode + rate.hashCode;

  factory PositionAnchor.fromJson(Map<String, dynamic> json) =>
      _$PositionAnchorFromJson(json);

  Map<String, dynamic> toJson() => _$PositionAnchorToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}
