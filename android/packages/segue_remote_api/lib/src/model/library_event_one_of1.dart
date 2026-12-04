//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:copy_with_extension/copy_with_extension.dart';
import 'package:json_annotation/json_annotation.dart';

part 'library_event_one_of1.g.dart';

@CopyWith()
@JsonSerializable(
  checked: true,
  createToJson: true,
  disallowUnrecognizedKeys: false,
  explicitToJson: true,
)
class LibraryEventOneOf1 {
  /// Returns a new [LibraryEventOneOf1] instance.
  LibraryEventOneOf1({
    required this.done,

    required this.phase,

    this.total,

    required this.type,
  });

  /// Items done in this phase.
  // minimum: 0
  @JsonKey(name: r'done', required: true, includeIfNull: false)
  final int done;

  /// Current phase.
  @JsonKey(name: r'phase', required: true, includeIfNull: false)
  final String phase;

  /// Items expected, when known.
  // minimum: 0
  @JsonKey(name: r'total', required: false, includeIfNull: false)
  final int? total;

  @JsonKey(name: r'type', required: true, includeIfNull: false)
  final LibraryEventOneOf1TypeEnum type;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is LibraryEventOneOf1 &&
          other.done == done &&
          other.phase == phase &&
          other.total == total &&
          other.type == type;

  @override
  int get hashCode =>
      done.hashCode +
      phase.hashCode +
      (total == null ? 0 : total.hashCode) +
      type.hashCode;

  factory LibraryEventOneOf1.fromJson(Map<String, dynamic> json) =>
      _$LibraryEventOneOf1FromJson(json);

  Map<String, dynamic> toJson() => _$LibraryEventOneOf1ToJson(this);

  @override
  String toString() {
    return toJson().toString();
  }
}

enum LibraryEventOneOf1TypeEnum {
  @JsonValue(r'syncProgress')
  syncProgress(r'syncProgress');

  const LibraryEventOneOf1TypeEnum(this.value);

  final String value;

  @override
  String toString() => value;
}
