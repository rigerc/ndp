import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../l10n/app_localizations.dart';
import '../../state/session.dart';
import '../theme.dart';

/// Shown instead of a tab's content when no desktop is connected.
///
/// Returns null while the desktop is connected and has sent its state.
class ConnectionGate extends ConsumerWidget {
  const ConnectionGate({super.key, required this.builder});

  final WidgetBuilder builder;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final session = ref.watch(sessionProvider);
    final (title, body, action) = switch (session.status) {
      LinkStatus.none => (l.noDesktopPaired, l.pairPrompt, true),
      LinkStatus.revoked => (
        l.removedTitle(session.desktop?.name ?? ''),
        l.removedBody,
        true,
      ),
      LinkStatus.connecting when session.data == null => (
        l.connectingTitle,
        l.connectingBody,
        false,
      ),
      LinkStatus.offline when session.data == null => (
        l.offlineTitle,
        l.offlineBody,
        false,
      ),
      _ => ('', '', false),
    };
    if (title.isEmpty) return builder(context);
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(32),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              title,
              textAlign: TextAlign.center,
              style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 8),
            Text(
              body,
              textAlign: TextAlign.center,
              style: const TextStyle(color: SegueColors.darkMuted),
            ),
            const SizedBox(height: 20),
            if (action)
              FilledButton(
                onPressed: () => context.go('/devices'),
                child: Text(l.addDesktop),
              )
            else if (session.status == LinkStatus.offline)
              OutlinedButton(
                onPressed: () => ref.read(sessionProvider.notifier).retryNow(),
                child: Text(l.retry),
              )
            else
              const CircularProgressIndicator(),
          ],
        ),
      ),
    );
  }
}
