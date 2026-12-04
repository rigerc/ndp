import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:ndp_remote/main.dart' as app;

/// Run on a device or emulator:
///
///     flutter test integration_test -d emulator-5554 \
///       --dart-define=SEGUE_ADDRESS=10.0.2.2:47290 \
///       --dart-define=SEGUE_CODE=123456
///
/// The address and code come from `cargo run -p ndp-remote --example
/// headless`. Without them only the unpaired screen is checked.
const _address = String.fromEnvironment('SEGUE_ADDRESS');
const _code = String.fromEnvironment('SEGUE_CODE');

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('opens on Add a desktop when nothing is paired', (tester) async {
    app.main();
    await tester.pump(const Duration(seconds: 2));
    expect(find.text('Add a desktop'), findsWidgets);
  });

  testWidgets(
    'pairs with the headless desktop by address and shows its player',
    (tester) async {
      app.main();
      await tester.pump(const Duration(seconds: 2));
      await tester.tap(find.byKey(const ValueKey('enter-code')));
      await tester.pump(const Duration(seconds: 1));
      await tester.enterText(
        find.byKey(const ValueKey('manual-address')),
        _address,
      );
      await tester.tap(find.byKey(const ValueKey('manual-continue')));
      await tester.pump(const Duration(seconds: 3));
      expect(find.byKey(const ValueKey('short-fingerprint')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('fingerprint-matches')));
      await tester.pump(const Duration(seconds: 1));
      await tester.enterText(find.byKey(const ValueKey('pairing-code')), _code);
      await tester.tap(find.byKey(const ValueKey('pair-submit')));
      await tester.pump(const Duration(seconds: 5));
      expect(find.text('Connected to'), findsOneWidget);
    },
    skip: _address.isEmpty || _code.isEmpty,
  );
}
