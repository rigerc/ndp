import 'dart:async';
import 'dart:convert';

import 'package:nsd/nsd.dart' as nsd;

import '../pairing/pairing_payload.dart';

/// A Segue desktop found with mDNS (`_segue._tcp`, TXT `v=1`, `fp`, `id`).
class DiscoveredDesktop {
  const DiscoveredDesktop({
    required this.name,
    required this.addresses,
    this.fingerprint,
    this.id,
  });

  final String name;
  final List<HostPort> addresses;

  /// The fingerprint the desktop advertises. It is only a hint: the phone
  /// compares it with the certificate it actually sees.
  final String? fingerprint;
  final String? id;
}

abstract class DiscoveryService {
  /// Desktops on the network, as a growing list. The stream errors when the
  /// platform cannot search (no Wi-Fi, no permission).
  Stream<List<DiscoveredDesktop>> discover();
}

/// Reads one resolved service; null when it has no usable address.
DiscoveredDesktop? desktopFromService({
  required String? name,
  required String? host,
  required int? port,
  required List<String> addresses,
  required Map<String, List<int>?>? txt,
}) {
  if (port == null) return null;
  String? text(String key) {
    final bytes = txt?[key];
    if (bytes == null) return null;
    try {
      return utf8.decode(bytes);
    } on FormatException {
      return null;
    }
  }

  final found = <HostPort>[];
  // IPv4 first: link-local IPv6 needs a zone id that a URL cannot carry.
  for (final a in addresses) {
    if (!a.contains(':')) found.add(HostPort(a, port));
  }
  for (final a in addresses) {
    if (a.contains(':') && !a.toLowerCase().startsWith('fe80')) {
      found.add(HostPort(a, port));
    }
  }
  if (found.isEmpty && host != null && host.isNotEmpty) {
    found.add(HostPort(host.replaceAll(RegExp(r'\.$'), ''), port));
  }
  if (found.isEmpty) return null;
  final fp = text('fp')?.toLowerCase();
  return DiscoveredDesktop(
    name: name ?? host ?? found.first.host,
    addresses: found,
    fingerprint: fp != null && RegExp(r'^[0-9a-f]{64}$').hasMatch(fp)
        ? fp
        : null,
    id: text('id'),
  );
}

class NsdDiscoveryService implements DiscoveryService {
  @override
  Stream<List<DiscoveredDesktop>> discover() {
    nsd.Discovery? discovery;
    late final StreamController<List<DiscoveredDesktop>> controller;
    void emit() {
      final d = discovery;
      if (d == null || controller.isClosed) return;
      controller.add([
        for (final s in d.services)
          ?desktopFromService(
            name: s.name,
            host: s.host,
            port: s.port,
            addresses: [for (final a in s.addresses ?? []) a.address],
            txt: s.txt,
          ),
      ]);
    }

    controller = StreamController<List<DiscoveredDesktop>>(
      onListen: () async {
        try {
          discovery = await nsd.startDiscovery(
            '_segue._tcp',
            ipLookupType: nsd.IpLookupType.any,
          );
          discovery!.addListener(emit);
          emit();
        } on Object catch (e) {
          if (!controller.isClosed) controller.addError(e);
        }
      },
      onCancel: () async {
        final d = discovery;
        discovery = null;
        if (d != null) {
          d.removeListener(emit);
          try {
            await nsd.stopDiscovery(d);
          } on Object {
            // Already stopped.
          }
        }
      },
    );
    return controller.stream;
  }
}
