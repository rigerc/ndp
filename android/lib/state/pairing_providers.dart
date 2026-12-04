import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import '../data/discovery/discovery.dart';
import '../data/pairing/pairing_service.dart';
import '../l10n/app_localizations.dart';

final pairingServiceProvider = Provider<PairingService>(
  (ref) => DioPairingService(),
);

final discoveryServiceProvider = Provider<DiscoveryService>(
  (ref) => NsdDiscoveryService(),
);

/// Desktops found with mDNS. Errors when the platform cannot search.
final discoveredDesktopsProvider =
    StreamProvider.autoDispose<List<DiscoveredDesktop>>(
      (ref) => ref.watch(discoveryServiceProvider).discover(),
    );

/// Builds the camera view; calls [onCode] with each scanned text. Replaced
/// in tests.
typedef QrScannerBuilder =
    Widget Function(BuildContext context, void Function(String text) onCode);

final qrScannerBuilderProvider = Provider<QrScannerBuilder>(
  (ref) =>
      (context, onCode) => MobileScanner(
        onDetect: (capture) {
          for (final code in capture.barcodes) {
            final text = code.rawValue;
            if (text != null) {
              onCode(text);
              return;
            }
          }
        },
        errorBuilder: (context, error) => Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Text(
              AppLocalizations.of(context).cameraUnavailable,
              textAlign: TextAlign.center,
            ),
          ),
        ),
      ),
);
