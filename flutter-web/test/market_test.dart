import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_market/main.dart' as app;

void main() {
  testWidgets('filter, add, review and empty a basket', (tester) async {
    app.main();
    await tester.pumpAndSettle();
    expect(tester.binding.semanticsEnabled, isTrue);
    await tester.enterText(find.byType(TextField), 'apple');
    await tester.pump();
    expect(find.text('Blood orange'), findsNothing);
    await tester.tap(find.text('Pink Lady apple').first);
    await tester.pump();
    await tester.tap(find.text('View basket  ·  1'));
    await tester.pumpAndSettle();
    expect(find.text(r'$2.85'), findsNWidgets(2));
    await tester.tap(find.text('Empty'));
    await tester.pump();
    expect(find.text('Your basket is empty'), findsOneWidget);
    await tester.pumpWidget(const SizedBox.shrink());
  }, semanticsEnabled: false);
}
