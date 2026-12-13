use std::collections::BTreeMap;

pub const GROUPS: [&str; 5] = ["All", "Fruit", "Bakery", "Drinks", "Dairy"];
pub const TINT: [u32; 5] = [0xffffff, 0xffdac7, 0xffebae, 0xcde6ff, 0xdfd7fa];
// Name, department, unit, price in cents.
pub const PRODUCTS: [(&str, usize, &str, u64); 20] = [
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
pub fn money(n: u64) -> String {
    format!("${}.{:02}", n / 100, n % 100)
}
#[derive(Default)]
pub struct Market {
    pub query: String,
    pub group: usize,
    pub review: bool,
    pub cart: BTreeMap<usize, u64>,
    pub ids: Vec<usize>,
    pub len: usize,
}
impl Market {
    pub fn reset(&mut self) {
        let q = self.query.trim().to_ascii_lowercase();
        let sku = q.trim_start_matches('#').parse::<usize>().ok();
        self.ids = if self.review {
            self.cart.keys().copied().collect()
        } else {
            PRODUCTS
                .iter()
                .enumerate()
                .filter_map(|(i, (name, g, _, _))| {
                    if self.group != 0 && self.group != *g {
                        return None;
                    }
                    if let Some(id) = sku {
                        return id.checked_sub(1).filter(|x| x % PRODUCTS.len() == i);
                    }
                    (name.to_ascii_lowercase().contains(&q)
                        || GROUPS[*g].to_ascii_lowercase().contains(&q))
                    .then_some(i)
                })
                .collect()
        };
        self.len = if self.review || sku.is_some() || self.ids.is_empty() {
            self.ids.len()
        } else {
            10000
        };
    }
    pub fn id(&self, i: usize) -> usize {
        self.ids[i % self.ids.len()] + i / self.ids.len() * PRODUCTS.len()
    }
    pub fn grow(&mut self, end: usize) {
        if self.len >= 10000 && !self.review && end + 40 >= self.len {
            self.len += 10000
        }
    }
    pub fn change(&mut self, id: usize, add: bool) {
        let n = self.cart.entry(id).or_default();
        if add {
            *n += 1
        } else {
            *n = n.saturating_sub(1)
        }
        if *n == 0 {
            self.cart.remove(&id);
            if self.review {
                self.reset()
            }
        }
    }
    pub fn footer(&self) -> (String, String) {
        let label = if self.review {
            "Back to products"
        } else {
            "View basket"
        };
        (
            format!("{label} · {}", self.cart.values().sum::<u64>()),
            money(
                self.cart
                    .iter()
                    .map(|(i, n)| PRODUCTS[i % PRODUCTS.len()].3 * n)
                    .sum(),
            ),
        )
    }
}

#[test]
fn filtered_batches_and_basket() {
    let mut m = Market::default();
    m.query = "apple".into();
    m.reset();
    assert_eq!(m.id(0), 4);
    assert_eq!(m.id(1), 10);
    m.grow(9990);
    assert_eq!(m.len, 20000);
    assert_eq!(m.id(10000), 100004);
    m.query = "#000005".into();
    m.reset();
    assert_eq!(m.len, 1);
    m.change(m.id(0), true);
    m.change(4, true);
    assert_eq!(m.footer().1, "$5.70");
    m.review = true;
    m.reset();
    m.change(4, false);
    assert_eq!(m.footer().1, "$2.85");
    m.change(4, false);
    assert_eq!(m.len, 0);
}
