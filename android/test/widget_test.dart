import 'package:flutter_test/flutter_test.dart';
import 'package:ndp_remote/main.dart';

void main() {
  testWidgets('shows the unpaired remote', (tester) async {
    await tester.pumpWidget(const RemoteApp());
    await tester.pumpAndSettle();

    expect(find.text('No desktop paired'), findsOneWidget);
  });
}
