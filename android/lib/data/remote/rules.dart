/// Turns a smart playlist's rules JSON (Navidrome's format) into rows a
/// person can read.
///
/// `{"all": [ {"contains": {"title": "love"}}, {"any": [ ... ]} ],
///   "sort": "title", "order": "asc", "limit": 100}`
///
/// A group is `all` or `any` holding rules; a rule is `{operator: {field:
/// value}}`. Everything unknown is shown as it is, never dropped.
sealed class RuleRow {
  const RuleRow(this.depth);

  /// 0 for the top group, one more per nested group.
  final int depth;
}

class RuleGroup extends RuleRow {
  const RuleGroup(super.depth, {required this.matchAll});
  final bool matchAll;
}

class RuleCondition extends RuleRow {
  const RuleCondition(
    super.depth, {
    required this.field,
    required this.operator,
    required this.value,
  });
  final String field;

  /// The operator as the desktop names it (`contains`, `gt`, `inTheLast`).
  final String operator;
  final String value;
}

/// `sort`, `order`, `limit` or `offset` of the playlist.
class RuleOption extends RuleRow {
  const RuleOption(this.name, this.value) : super(0);
  final String name;
  final String value;
}

/// Flattens [rules] depth first. Returns an empty list when it is not a
/// recognisable rules object.
List<RuleRow> ruleRows(Object? rules) {
  final out = <RuleRow>[];
  if (rules is! Map) return out;
  _group(rules, 0, out);
  for (final key in const ['sort', 'order', 'limit', 'offset']) {
    final v = rules[key];
    if (v != null && '$v'.isNotEmpty) out.add(RuleOption(key, '$v'));
  }
  return out;
}

void _group(Map<dynamic, dynamic> node, int depth, List<RuleRow> out) {
  final matchAll = node['all'] is List;
  final children = node['all'] is List
      ? node['all'] as List
      : node['any'] is List
      ? node['any'] as List
      : null;
  if (children == null) {
    _rule(node, depth, out);
    return;
  }
  out.add(RuleGroup(depth, matchAll: matchAll));
  for (final child in children) {
    if (child is Map) {
      if (child['all'] is List || child['any'] is List) {
        _group(child, depth + 1, out);
      } else {
        _rule(child, depth + 1, out);
      }
    }
  }
}

void _rule(Map<dynamic, dynamic> node, int depth, List<RuleRow> out) {
  for (final entry in node.entries) {
    final operator = '${entry.key}';
    final body = entry.value;
    if (body is Map && body.isNotEmpty) {
      for (final field in body.entries) {
        out.add(
          RuleCondition(
            depth,
            field: _humanField('${field.key}'),
            operator: operator,
            value: _humanValue(field.value),
          ),
        );
      }
    } else if (['sort', 'order', 'limit', 'offset'].contains(operator)) {
      // Handled as options at the top level.
    } else {
      out.add(
        RuleCondition(
          depth,
          field: _humanField(operator),
          operator: '',
          value: _humanValue(body),
        ),
      );
    }
  }
}

/// `dateadded` and `albumArtist` become `Dateadded` and `Album artist`.
String _humanField(String key) {
  final spaced = key
      .replaceAllMapped(RegExp(r'([a-z])([A-Z])'), (m) => '${m[1]} ${m[2]}')
      .replaceAll('_', ' ')
      .toLowerCase();
  return spaced.isEmpty
      ? spaced
      : '${spaced[0].toUpperCase()}${spaced.substring(1)}';
}

String _humanValue(Object? v) {
  if (v is List) return v.map(_humanValue).join(', ');
  if (v is Map) {
    return v.entries.map((e) => '${e.key}: ${_humanValue(e.value)}').join(', ');
  }
  return '$v';
}
