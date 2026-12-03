import 'package:flutter/material.dart';

import 'l10n/app_localizations.dart';

void main() {
  runApp(const RemoteApp());
}

class RemoteApp extends StatelessWidget {
  const RemoteApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      onGenerateTitle: (context) => AppLocalizations.of(context).remoteTitle,
      debugShowCheckedModeBanner: false,
      localizationsDelegates: AppLocalizations.localizationsDelegates,
      supportedLocales: AppLocalizations.supportedLocales,
      theme: ThemeData.from(colorScheme: const ColorScheme.dark()),
      home: const _RemoteHome(),
    );
  }
}

class _RemoteHome extends StatelessWidget {
  const _RemoteHome();

  @override
  Widget build(BuildContext context) {
    final strings = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(strings.remoteTitle)),
      body: Center(child: Text(strings.noDesktopPaired)),
    );
  }
}
