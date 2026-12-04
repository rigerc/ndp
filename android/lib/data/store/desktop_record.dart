import '../pairing/pairing_payload.dart';

/// A paired desktop: everything needed to reconnect.
class DesktopRecord {
  const DesktopRecord({
    required this.id,
    required this.name,
    required this.token,
    required this.fingerprint,
    required this.addresses,
  });

  /// The desktop's stable id (from `PairResponse.desktop.id`).
  final String id;
  final String name;

  /// The bearer token from pairing.
  final String token;

  /// Lower-case hex SHA-256 of the certificate to pin.
  final String fingerprint;

  /// Addresses to try, best first.
  final List<HostPort> addresses;

  /// The same record with [address] moved to the front (added if new).
  DesktopRecord withPreferred(HostPort address) {
    final rest = addresses.where((a) => a != address);
    return copyWith(addresses: [address, ...rest]);
  }

  DesktopRecord copyWith({String? name, List<HostPort>? addresses}) =>
      DesktopRecord(
        id: id,
        name: name ?? this.name,
        token: token,
        fingerprint: fingerprint,
        addresses: addresses ?? this.addresses,
      );

  Map<String, Object?> toJson() => {
    'id': id,
    'name': name,
    'token': token,
    'fingerprint': fingerprint,
    'addresses': [for (final a in addresses) a.toString()],
  };

  static DesktopRecord? tryFromJson(Object? json) {
    if (json is! Map) return null;
    final id = json['id'];
    final token = json['token'];
    final fp = json['fingerprint'];
    if (id is! String || token is! String || fp is! String) return null;
    final list = json['addresses'];
    return DesktopRecord(
      id: id,
      name: json['name'] is String ? json['name'] as String : id,
      token: token,
      fingerprint: fp,
      addresses: [
        if (list is List)
          for (final a in list)
            if (a is String && HostPort.tryParse(a) != null)
              HostPort.tryParse(a)!,
      ],
    );
  }
}
