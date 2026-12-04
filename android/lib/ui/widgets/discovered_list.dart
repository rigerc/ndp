import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../../state/pairing_providers.dart';
import '../../state/session.dart';
import '../../data/discovery/discovery.dart';
import 'package:go_router/go_router.dart';
import '../screens/pair_flow.dart';
import 'library_widgets.dart';
import '../theme.dart';

/// "On this network": desktops found with mDNS, with graceful fallbacks.
class DiscoveredList extends ConsumerWidget {
  const DiscoveredList({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final found = ref.watch(discoveredDesktopsProvider);
    final paired = ref.watch(sessionProvider.select((s) => s.desktops));
    return found.when(
      loading: () => Text(
        l.searchingNetwork,
        style: const TextStyle(color: SegueColors.darkMuted),
      ),
      error: (_, _) => Text(
        l.discoveryFailed,
        key: const ValueKey('discovery-failed'),
        style: const TextStyle(color: SegueColors.darkMuted),
      ),
      data: (list) => list.isEmpty
          ? Text(
              l.noDesktopsOnNetwork,
              style: const TextStyle(color: SegueColors.darkMuted),
            )
          : Column(
              children: [
                for (final d in list)
                  DiscoveredRow(
                    desktop: d,
                    paired: paired.any((p) => d.id != null && p.id == d.id),
                  ),
              ],
            ),
    );
  }
}

/// One desktop from mDNS: "Ready to pair" with a Pair button.
class DiscoveredRow extends StatelessWidget {
  const DiscoveredRow({super.key, required this.desktop, required this.paired});
  final DiscoveredDesktop desktop;
  final bool paired;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Container(
      constraints: const BoxConstraints(minHeight: 62),
      decoration: const BoxDecoration(
        border: Border(bottom: BorderSide(color: SegueColors.line)),
      ),
      child: Row(
        children: [
          TileIcon(Icons.desktop_windows_outlined),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  desktop.name,
                  style: const TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                Text(
                  paired ? l.pairedConnected : l.readyToPair,
                  style: const TextStyle(
                    fontSize: 11,
                    color: SegueColors.darkMuted,
                  ),
                ),
              ],
            ),
          ),
          if (!paired)
            TextButton(
              key: ValueKey('pair-${desktop.name}'),
              onPressed: () => context.push(
                '/devices/pair',
                extra: PairTarget(
                  addresses: desktop.addresses,
                  name: desktop.name,
                  advertisedFingerprint: desktop.fingerprint,
                ),
              ),
              child: Text(l.pair),
            ),
        ],
      ),
    );
  }
}
