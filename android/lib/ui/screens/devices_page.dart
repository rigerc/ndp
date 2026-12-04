import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../data/store/desktop_record.dart';
import '../../l10n/app_localizations.dart';
import '../../state/session.dart';
import '../theme.dart';
import '../widgets/library_widgets.dart';
import '../widgets/discovered_list.dart';

/// "Add a desktop" plus the list of paired desktops.
class DevicesPage extends ConsumerWidget {
  const DevicesPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider);
    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 15, 16, 18),
      children: [
        Text(
          l.addDesktop,
          style: const TextStyle(fontSize: 34, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 8),
        Text(
          l.addDesktopIntro,
          style: const TextStyle(color: SegueColors.darkMuted),
        ),
        const SizedBox(height: 14),
        Container(
          constraints: const BoxConstraints(minHeight: 170),
          decoration: BoxDecoration(
            color: SegueColors.surface,
            borderRadius: BorderRadius.circular(14),
            border: Border.all(color: SegueColors.line),
          ),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Container(
                width: 84,
                height: 84,
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(12),
                  border: Border.all(color: SegueColors.actionDark, width: 2),
                ),
                child: const Icon(Icons.qr_code_scanner, size: 38),
              ),
              const SizedBox(height: 12),
              FilledButton.icon(
                key: const ValueKey('scan-qr'),
                onPressed: () => context.push('/devices/scan'),
                icon: const Icon(Icons.photo_camera_outlined),
                label: Text(l.scanQr),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        OutlinedButton(
          key: const ValueKey('enter-code'),
          onPressed: () => context.push('/devices/choose'),
          child: Text(l.enterPairingCode),
        ),
        const SizedBox(height: 6),
        SectionTitle(l.onThisNetwork),
        const DiscoveredList(),
        if (session.desktops.isNotEmpty) ...[
          SectionTitle(l.pairedDesktops),
          for (final d in session.desktops)
            _PairedRow(
              record: d,
              current: d.id == session.desktop?.id,
              status: d.id == session.desktop?.id ? session.status : null,
            ),
        ],
      ],
    );
  }
}

class _PairedRow extends ConsumerWidget {
  const _PairedRow({
    required this.record,
    required this.current,
    required this.status,
  });
  final DesktopRecord record;
  final bool current;
  final LinkStatus? status;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final detail = switch (status) {
      LinkStatus.connected => l.pairedConnected,
      LinkStatus.connecting => l.statusConnectingTo,
      LinkStatus.offline => l.statusOffline,
      _ => l.pairedDesktop,
    };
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
                  record.name,
                  style: const TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                Text(
                  detail,
                  style: const TextStyle(
                    fontSize: 11,
                    color: SegueColors.darkMuted,
                  ),
                ),
              ],
            ),
          ),
          if (!current)
            TextButton(
              key: ValueKey('switch-${record.id}'),
              onPressed: () =>
                  ref.read(sessionProvider.notifier).switchTo(record.id),
              child: Text(l.switchTo),
            ),
          TextButton(
            key: ValueKey('forget-${record.id}'),
            style: TextButton.styleFrom(foregroundColor: SegueColors.error),
            onPressed: () async {
              final ok = await showDialog<bool>(
                context: context,
                builder: (context) => AlertDialog(
                  title: Text(l.forgetTitle(record.name)),
                  content: Text(l.forgetBody),
                  actions: [
                    TextButton(
                      onPressed: () => Navigator.pop(context, false),
                      child: Text(l.cancel),
                    ),
                    TextButton(
                      key: const ValueKey('forget-confirm'),
                      onPressed: () => Navigator.pop(context, true),
                      child: Text(l.forget),
                    ),
                  ],
                ),
              );
              if (ok == true) {
                await ref.read(sessionProvider.notifier).forget(record.id);
              }
            },
            child: Text(l.forget),
          ),
        ],
      ),
    );
  }
}
