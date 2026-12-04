import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../l10n/app_localizations.dart';
import 'widgets/mini_player.dart';
import 'widgets/status_header.dart';

/// Header, the current tab, the mini player (on Library) and the bottom nav.
class ShellScaffold extends StatelessWidget {
  const ShellScaffold({super.key, required this.navigationShell});

  final StatefulNavigationShell navigationShell;

  static const libraryBranch = 1;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final index = navigationShell.currentIndex;
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: Column(
          children: [
            const StatusHeader(),
            Expanded(child: navigationShell),
            if (index == libraryBranch)
              MiniPlayer(onOpen: () => navigationShell.goBranch(0)),
          ],
        ),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: index,
        onDestinationSelected: (i) => navigationShell.goBranch(
          i,
          initialLocation: i == navigationShell.currentIndex,
        ),
        destinations: [
          NavigationDestination(
            icon: const Icon(Icons.graphic_eq),
            label: l.navNowPlaying,
          ),
          NavigationDestination(
            icon: const Icon(Icons.library_music_outlined),
            selectedIcon: const Icon(Icons.library_music),
            label: l.navLibrary,
          ),
          NavigationDestination(
            icon: const Icon(Icons.devices_outlined),
            selectedIcon: const Icon(Icons.devices),
            label: l.navDevices,
          ),
        ],
      ),
    );
  }
}
