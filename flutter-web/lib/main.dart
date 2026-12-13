import 'package:flutter/semantics.dart';
import 'package:material_ui/material_ui.dart';

const ink = Color(0xff143c34), lime = Color(0xffd4fa85);
const groups = ['All', 'Fruit', 'Bakery', 'Drinks', 'Dairy'];
const tints = [
  Colors.white,
  Color(0xffffdac7),
  Color(0xffffebae),
  Color(0xffcde6ff),
  Color(0xffdfd7fa),
];
const products = [
  ("Blood orange", 1, "1 kg", 329),
  ("Sourdough", 2, "500 g", 450),
  ("Cold brew", 3, "330 ml", 375),
  ("Greek yogurt", 4, "250 g", 195),
  ("Pink Lady apple", 1, "1 kg", 285),
  ("Butter croissant", 2, "1 pc", 210),
  ("Sparkling water", 3, "1 L", 125),
  ("Fresh milk", 4, "1 L", 189),
  ("Blueberries", 1, "125 g", 395),
  ("Sesame bagel", 2, "1 pc", 185),
  ("Apple juice", 3, "750 ml", 345),
  ("Salted butter", 4, "250 g", 399),
  ("Banana", 1, "1 kg", 175),
  ("Rye bread", 2, "400 g", 295),
  ("Iced tea", 3, "330 ml", 275),
  ("Cheddar", 4, "200 g", 415),
  ("Strawberries", 1, "250 g", 395),
  ("Lemon cake", 2, "1 slice", 325),
  ("Ginger beer", 3, "330 ml", 280),
  ("Mozzarella", 4, "125 g", 240),
];
String money(int cents) => r'$' + (cents / 100).toStringAsFixed(2);
void main() => runApp(
  MaterialApp(
    debugShowCheckedModeBanner: false,
    theme: ThemeData(fontFamily: 'Plex', colorSchemeSeed: ink),
    home: const Market(),
  ),
);

class Market extends StatefulWidget {
  const Market({super.key});
  @override
  State<Market> createState() => _MarketState();
}

class _MarketState extends State<Market> {
  late final SemanticsHandle _semantics;
  final search = TextEditingController();
  final scroll = ScrollController();
  final cart = <int, int>{};
  bool review = false;
  int group = 0, limit = 10000;
  @override
  void initState() {
    super.initState();
    // Expose the catalog to screen readers without a browser opt-in.
    _semantics = SemanticsBinding.instance.ensureSemantics();
    scroll.addListener(() {
      if (!review &&
          scroll.position.extentAfter < 3000 &&
          scroll.position.maxScrollExtent > 0) {
        setState(() => limit += 10000);
      }
    });
  }

  @override
  void dispose() {
    _semantics.dispose();
    scroll.dispose();
    search.dispose();
    super.dispose();
  }

  void reset() {
    if (scroll.hasClients) scroll.jumpTo(0);
    setState(() => limit = 10000);
  }

  void change(int id, int delta) {
    FocusScope.of(context).unfocus();
    setState(() {
      final n = (cart[id] ?? 0) + delta;
      if (n > 0) {
        cart[id] = n;
      } else {
        cart.remove(id);
      }
    });
  }

  Widget label(String value, [double size = 16, Color color = ink]) => Text(
    value,
    maxLines: 1,
    overflow: TextOverflow.ellipsis,
    style: TextStyle(color: color, fontSize: size),
  );
  Widget button(String text, Color bg, Color fg, VoidCallback action) =>
      InkWell(
        onTap: action,
        child: Container(
          width: 44,
          height: 44,
          alignment: Alignment.center,
          decoration: BoxDecoration(shape: BoxShape.circle, color: bg),
          child: label(text, 20, fg),
        ),
      );
  Widget item(int id) {
    final (name, category, unit, price) = products[id % products.length];
    final qty = cart[id] ?? 0;
    return InkWell(
      onTap: () => change(id, 1),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 16),
        decoration: BoxDecoration(
          color: qty > 0 ? const Color(0xfff3faeb) : Colors.white,
          border: const Border(bottom: BorderSide(color: Color(0xffe4ebe6))),
        ),
        child: Row(
          spacing: 12,
          children: [
            Container(
              width: 42,
              height: 42,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: tints[category],
                borderRadius: BorderRadius.circular(8),
              ),
              child: label(name.substring(0, 2).toUpperCase(), 18),
            ),
            Expanded(
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  label(name),
                  label(
                    '#${(id + 1).toString().padLeft(6, "0")}  ·  $unit',
                    12,
                    const Color(0xff60766f),
                  ),
                ],
              ),
            ),
            label(money(price), 14),
            if (qty > 0) ...[
              button('-', const Color(0xffe0ece3), ink, () => change(id, -1)),
              label('$qty'),
            ],
            button('+', ink, lime, () => change(id, 1)),
          ],
        ),
      ),
    );
  }

  Widget catalog() {
    final q = search.text.trim().toLowerCase();
    final sku = int.tryParse(q.replaceFirst(RegExp(r'^#'), ''));
    bool matches(int id) =>
        group == 0 || products[id % products.length].$2 == group;
    final ids = review
        ? (cart.keys.toList()..sort())
        : sku != null
        ? [if (sku > 0 && matches(sku - 1)) sku - 1]
        : [
            for (int i = 0; i < products.length; i++)
              if (matches(i) && products[i].$1.toLowerCase().contains(q)) i,
          ];
    if (ids.isEmpty) {
      return Center(
        child: label(review ? 'Your basket is empty' : 'No products found'),
      );
    }
    return ListView.builder(
      controller: scroll,
      itemExtent: 76,
      itemCount: review || sku != null ? ids.length : limit,
      itemBuilder: (_, i) =>
          item(ids[i % ids.length] + i ~/ ids.length * products.length),
    );
  }

  @override
  Widget build(BuildContext context) {
    final count = cart.values.fold(0, (a, b) => a + b);
    final total = cart.entries.fold(
      0,
      (a, e) => a + e.value * products[e.key % products.length].$4,
    );
    return Scaffold(
      backgroundColor: Colors.white,
      body: SafeArea(
        child: Column(
          children: [
            Container(
              color: ink,
              padding: const EdgeInsets.all(16),
              child: Column(
                spacing: 12,
                children: [
                  SizedBox(
                    height: 32,
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        label(
                          review ? 'Your basket' : 'Market',
                          20,
                          Colors.white,
                        ),
                        label('FLUTTER', 12, lime),
                      ],
                    ),
                  ),
                  if (!review) ...[
                    Container(
                      height: 48,
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: Colors.white,
                        borderRadius: BorderRadius.circular(8),
                      ),
                      child: Row(
                        children: [
                          Expanded(
                            child: TextField(
                              controller: search,
                              onChanged: (_) => reset(),
                              style: const TextStyle(color: ink),
                              decoration: const InputDecoration(
                                border: InputBorder.none,
                                hintText: 'Search products or SKU',
                              ),
                            ),
                          ),
                          TextButton(
                            onPressed: () {
                              search.clear();
                              reset();
                            },
                            child: label('Clear', 14),
                          ),
                        ],
                      ),
                    ),
                    Row(
                      spacing: 4,
                      children: [
                        for (int i = 0; i < groups.length; i++)
                          Expanded(
                            child: InkWell(
                              onTap: () {
                                group = i;
                                reset();
                              },
                              child: Container(
                                height: 40,
                                alignment: Alignment.center,
                                decoration: BoxDecoration(
                                  color: i == group
                                      ? lime
                                      : const Color(0xff275248),
                                  borderRadius: BorderRadius.circular(8),
                                ),
                                child: label(
                                  groups[i],
                                  14,
                                  i == group ? ink : Colors.white,
                                ),
                              ),
                            ),
                          ),
                      ],
                    ),
                  ],
                ],
              ),
            ),
            Expanded(child: catalog()),
            Container(
              color: ink,
              padding: const EdgeInsets.all(12),
              child: Row(
                children: [
                  if (review)
                    TextButton(
                      onPressed: () => setState(cart.clear),
                      child: label('Empty', 16, Colors.white),
                    ),
                  Expanded(
                    child: InkWell(
                      onTap: () {
                        FocusScope.of(context).unfocus();
                        review = !review;
                        reset();
                      },
                      child: Container(
                        height: 52,
                        padding: const EdgeInsets.symmetric(horizontal: 16),
                        decoration: BoxDecoration(
                          color: lime,
                          borderRadius: BorderRadius.circular(8),
                        ),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            label(
                              '${review ? "Back to products" : "View basket"}  ·  $count',
                            ),
                            label(money(total)),
                          ],
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
