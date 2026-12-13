export const groups = ["All", "Fruit", "Bakery", "Drinks", "Dairy"];
export const tint = ["white", "#ffdac7", "#ffebae", "#cde6ff", "#dfd7fa"];
export const products = [
  ["Blood orange", 1, "1 kg", 329],
  ["Sourdough", 2, "500 g", 450],
  ["Cold brew", 3, "330 ml", 375],
  ["Greek yogurt", 4, "250 g", 195],
  ["Pink Lady apple", 1, "1 kg", 285],
  ["Butter croissant", 2, "1 pc", 210],
  ["Sparkling water", 3, "1 L", 125],
  ["Fresh milk", 4, "1 L", 189],
  ["Blueberries", 1, "125 g", 395],
  ["Sesame bagel", 2, "1 pc", 185],
  ["Apple juice", 3, "750 ml", 345],
  ["Salted butter", 4, "250 g", 399],
  ["Banana", 1, "1 kg", 175],
  ["Rye bread", 2, "400 g", 295],
  ["Iced tea", 3, "330 ml", 275],
  ["Cheddar", 4, "200 g", 415],
  ["Strawberries", 1, "250 g", 395],
  ["Lemon cake", 2, "1 slice", 325],
  ["Ginger beer", 3, "330 ml", 280],
  ["Mozzarella", 4, "125 g", 240],
];

export const product = id => products[id % products.length];
export const money = cents => '$' + (cents / 100).toFixed(2);

// Keep only one period of matches even when the list spans many batches.
export function catalog(query, group, limit) {
  const q = query.trim().toLowerCase();
  const matches = id => !group || product(id)[1] === group;
  if (/^#?\d+$/.test(q)) {
    const id = Number(q.replace('#', '')) - 1;
    return { length: Number(Number.isSafeInteger(id) && id >= 0 && matches(id)), at: () => id };
  }
  const ids = products.map((_, i) => i).filter(i => matches(i) && product(i)[0].toLowerCase().includes(q));
  return {
    length: ids.length ? limit : 0,
    at: i => ids[i % ids.length] + Math.floor(i / ids.length) * products.length
  };
}
