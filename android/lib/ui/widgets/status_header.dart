import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../l10n/app_localizations.dart';
import '../../state/session.dart';
import '../theme.dart';
import 'segue_mark.dart';

/// The top bar: the Segue mark and "Connected to (desktop name)" with a status
/// dot (green connected, amber connecting, grey offline, red removed).
class StatusHeader extends ConsumerWidget {
  const StatusHeader({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider);
    final name = session.desktop?.name ?? '';
    final (label, color) = switch (session.status) {
      LinkStatus.connected => (l.statusConnectedTo, SegueColors.green),
      LinkStatus.connecting => (l.statusConnectingTo, SegueColors.amber),
      LinkStatus.offline => (l.statusOffline, SegueColors.controlLine),
      LinkStatus.revoked => (l.statusRemovedBy, SegueColors.error),
      LinkStatus.none => (l.statusNoDesktop, SegueColors.controlLine),
    };
    final title = session.status == LinkStatus.none ? l.appName : name;
    return Container(
      constraints: const BoxConstraints(minHeight: 61),
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 5),
      decoration: const BoxDecoration(
        border: Border(bottom: BorderSide(color: SegueColors.line)),
      ),
      child: Row(
        children: [
          const SegueMark(size: 28),
          const SizedBox(width: 11),
          Expanded(
            child: Semantics(
              container: true,
              label: '$label $title',
              child: ExcludeSemantics(
                child: Row(
                  children: [
                    Flexible(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(
                            label,
                            style: const TextStyle(
                              fontSize: 10,
                              color: SegueColors.subtle,
                              letterSpacing: .4,
                            ),
                          ),
                          Text(
                            title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              fontSize: 13,
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(width: 9),
                    Container(
                      key: const ValueKey('status-dot'),
                      width: 7,
                      height: 7,
                      decoration: BoxDecoration(
                        color: color,
                        shape: BoxShape.circle,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
