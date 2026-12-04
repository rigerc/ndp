import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../l10n/app_localizations.dart';
import '../media/media_bridge.dart';
import '../state/session.dart';
import 'screens/detail_pages.dart';
import 'screens/devices_page.dart';
import 'screens/library_page.dart';
import 'screens/now_playing_page.dart';
import 'screens/pair_flow.dart';
import 'shell.dart';
import 'theme.dart';

GoRouter buildRouter() => GoRouter(
  initialLocation: '/playing',
  routes: [
    StatefulShellRoute.indexedStack(
      builder: (context, state, shell) => ShellScaffold(navigationShell: shell),
      branches: [
        StatefulShellBranch(
          routes: [
            GoRoute(
              path: '/playing',
              builder: (context, state) => const NowPlayingPage(),
            ),
          ],
        ),
        StatefulShellBranch(
          routes: [
            GoRoute(
              path: '/library',
              builder: (context, state) => const LibraryPage(),
              routes: [
                GoRoute(
                  path: 'album/:id',
                  builder: (context, state) =>
                      AlbumDetailPage(id: state.pathParameters['id']!),
                ),
                GoRoute(
                  path: 'artist/:id',
                  builder: (context, state) =>
                      ArtistDetailPage(id: state.pathParameters['id']!),
                ),
                GoRoute(
                  path: 'playlist/:id',
                  builder: (context, state) =>
                      PlaylistDetailPage(id: state.pathParameters['id']!),
                ),
              ],
            ),
          ],
        ),
        StatefulShellBranch(
          routes: [
            GoRoute(
              path: '/devices',
              builder: (context, state) => const DevicesPage(),
              routes: [
                GoRoute(
                  path: 'scan',
                  builder: (context, state) => const ScanPage(),
                ),
                GoRoute(
                  path: 'choose',
                  builder: (context, state) => const ChooseDesktopPage(),
                ),
                GoRoute(
                  path: 'pair',
                  builder: (context, state) =>
                      PairPage(target: state.extra! as PairTarget),
                ),
              ],
            ),
          ],
        ),
      ],
    ),
  ],
);

class RemoteApp extends ConsumerStatefulWidget {
  const RemoteApp({super.key});

  @override
  ConsumerState<RemoteApp> createState() => _RemoteAppState();
}

class _RemoteAppState extends ConsumerState<RemoteApp> {
  late final GoRouter _router = buildRouter();

  @override
  void initState() {
    super.initState();
    Future.microtask(() => ref.read(sessionProvider.notifier).start());
  }

  @override
  void dispose() {
    _router.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    // The media session follows the connection.
    ref.watch(mediaBridgeProvider);
    // With nothing paired, open on Devices once the store was read.
    ref.listen<Session>(sessionProvider, (previous, next) {
      if (!(previous?.loaded ?? false) &&
          next.loaded &&
          next.desktops.isEmpty) {
        _router.go('/devices');
      }
    });
    return MaterialApp.router(
      onGenerateTitle: (context) => AppLocalizations.of(context).remoteTitle,
      debugShowCheckedModeBanner: false,
      localizationsDelegates: AppLocalizations.localizationsDelegates,
      supportedLocales: AppLocalizations.supportedLocales,
      theme: buildTheme(),
      themeMode: ThemeMode.dark,
      darkTheme: buildTheme(),
      routerConfig: _router,
    );
  }
}
