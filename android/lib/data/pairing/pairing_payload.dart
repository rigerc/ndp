/// A `host:port` socket address; IPv6 hosts are written `[addr]:port`.
class HostPort {
  const HostPort(this.host, this.port);

  final String host;
  final int port;

  /// Parses `1.2.3.4:5`, `name:5` or `[fe80::1]:5`. Returns null when it is
  /// not an address.
  static HostPort? tryParse(String text) {
    final value = text.trim();
    if (value.isEmpty) return null;
    String host;
    String portText;
    if (value.startsWith('[')) {
      final end = value.indexOf(']');
      if (end < 0 || end + 1 >= value.length || value[end + 1] != ':') {
        return null;
      }
      host = value.substring(1, end);
      portText = value.substring(end + 2);
    } else {
      final colon = value.lastIndexOf(':');
      if (colon <= 0 || value.indexOf(':') != colon) return null;
      host = value.substring(0, colon);
      portText = value.substring(colon + 1);
    }
    final port = int.tryParse(portText);
    if (host.isEmpty || port == null || port < 1 || port > 65535) return null;
    return HostPort(host, port);
  }

  bool get isIpv6 => host.contains(':');

  /// `https://host:port` with IPv6 literals in brackets.
  String get baseUrl => 'https://${isIpv6 ? '[$host]' : host}:$port';

  @override
  String toString() => isIpv6 ? '[$host]:$port' : '$host:$port';

  @override
  bool operator ==(Object other) =>
      other is HostPort && other.host == host && other.port == port;

  @override
  int get hashCode => Object.hash(host, port);
}

/// What the desktop's pairing QR code says.
///
/// `segue://pair?h=<host>&a=<ip:port,...>&fp=<sha256 hex>&c=<code>&n=<name>`
class PairingPayload {
  const PairingPayload({
    required this.host,
    required this.addresses,
    required this.fingerprint,
    required this.code,
    required this.name,
  });

  final String host;
  final List<HostPort> addresses;

  /// Lower-case hex SHA-256 of the desktop's certificate.
  final String fingerprint;
  final String code;
  final String name;

  /// Parses a scanned QR text. Throws [FormatException] when it is not a
  /// Segue pairing code.
  static PairingPayload parse(String text) {
    final Uri uri;
    try {
      uri = Uri.parse(text.trim());
    } on FormatException {
      throw const FormatException('Not a Segue pairing code');
    }
    if (uri.scheme != 'segue' || uri.host != 'pair') {
      throw const FormatException('Not a Segue pairing code');
    }
    final q = uri.queryParameters;
    final fp = (q['fp'] ?? '').toLowerCase();
    if (!RegExp(r'^[0-9a-f]{64}$').hasMatch(fp)) {
      throw const FormatException('The pairing code has no fingerprint');
    }
    final code = q['c'] ?? '';
    if (code.isEmpty) {
      throw const FormatException('The pairing code has no code');
    }
    final addresses = [
      for (final part in _splitAddresses(q['a'] ?? ''))
        ?HostPort.tryParse(part),
    ];
    if (addresses.isEmpty) {
      throw const FormatException('The pairing code has no address');
    }
    final host = q['h'] ?? '';
    final name = (q['n'] ?? '').isEmpty ? host : q['n']!;
    return PairingPayload(
      host: host,
      addresses: addresses,
      fingerprint: fp,
      code: code,
      name: name,
    );
  }

  /// Splits on commas that are not inside `[...]`.
  static Iterable<String> _splitAddresses(String list) sync* {
    var depth = 0;
    var start = 0;
    for (var i = 0; i < list.length; i++) {
      final c = list[i];
      if (c == '[') depth++;
      if (c == ']') depth--;
      if (c == ',' && depth == 0) {
        yield list.substring(start, i);
        start = i + 1;
      }
    }
    if (start < list.length) yield list.substring(start);
  }
}
