import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'ui/app.dart';

export 'ui/app.dart' show RemoteApp;

void main() {
  runApp(const ProviderScope(child: RemoteApp()));
}
