import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:ndp_remote/main.dart' as app;

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('opens the unpaired remote on Android', (tester) async {
    app.main();
    await tester.pumpAndSettle();

    expect(find.text('No desktop paired'), findsOneWidget);
  });
}
