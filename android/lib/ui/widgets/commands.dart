import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../data/remote/remote_api.dart';
import '../../l10n/app_localizations.dart';
import '../../state/session.dart';

/// Runs a command on the connected desktop. A failure shows a snack bar
/// instead of throwing into the gesture handler.
Future<void> sendCommand(
  BuildContext context,
  WidgetRef ref,
  Future<void> Function(RemoteApi api) command, {
  String? done,
}) async {
  final api = ref.read(apiProvider);
  final messenger = ScaffoldMessenger.maybeOf(context);
  final failed = AppLocalizations.of(context).commandFailed;
  if (api == null) {
    messenger?.showSnackBar(SnackBar(content: Text(failed)));
    return;
  }
  try {
    await command(api);
    if (done != null) messenger?.showSnackBar(SnackBar(content: Text(done)));
  } on Object {
    messenger?.showSnackBar(SnackBar(content: Text(failed)));
  }
}
