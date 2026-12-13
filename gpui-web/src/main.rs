#![no_main]
mod input;
use gpui::{
    Context, Entity, UniformListScrollHandle, Window, WindowOptions, div, prelude::*, px, rgb,
    uniform_list,
};
use std::{borrow::Cow, collections::BTreeMap};
use wasm_bindgen::prelude::*;

const GROUPS: [&str; 5] = ["All", "Fruit", "Bakery", "Drinks", "Dairy"];
const TINT: [u32; 5] = [0xffffff, 0xffdac7, 0xffebae, 0xcde6ff, 0xdfd7fa];
// Name, department, unit, price in cents.
const PRODUCTS: [(&str, usize, &str, u64); 20] = [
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
const INK: u32 = 0x143c34;
const LIME: u32 = 0xd4fa85;
fn money(n: u64) -> String {
    format!("${}.{:02}", n / 100, n % 100)
}
struct Store {
    search: Entity<input::TextInput>,
    query: String,
    group: usize,
    matches: Vec<usize>,
    cart: BTreeMap<usize, u64>,
    reviewing: bool,
    scroll: UniformListScrollHandle,
    rows: usize,
}
impl Store {
    fn new(cx: &mut Context<Self>) -> Self {
        let search = input::create(cx);
        cx.observe(&search, |s, field, cx| {
            let q = field.read(cx).content.trim().to_lowercase();
            if s.query != q {
                s.query = q;
                s.filter(cx);
            }
        })
        .detach();
        Self {
            search,
            query: String::new(),
            group: 0,
            matches: (0..PRODUCTS.len()).collect(),
            cart: BTreeMap::new(),
            reviewing: false,
            scroll: UniformListScrollHandle::new(),
            rows: 10000,
        }
    }
    fn filter(&mut self, cx: &mut Context<Self>) {
        self.matches.clear();
        let sku = self.query.trim_start_matches('#').parse::<usize>().ok();
        for (i, (name, g, _, _)) in PRODUCTS.iter().enumerate() {
            if self.group != 0 && self.group != *g {
                continue;
            }
            if let Some(n) = sku {
                if n > 0 && (n - 1) % PRODUCTS.len() == i {
                    self.matches.push(n - 1)
                }
            } else if name.to_lowercase().contains(&self.query) {
                self.matches.push(i)
            }
        }
        self.rows = if sku.is_some() || self.matches.is_empty() {
            self.matches.len()
        } else {
            10000
        };
        self.scroll = UniformListScrollHandle::new();
        cx.notify();
    }
    fn change(&mut self, id: usize, add: bool, cx: &mut Context<Self>) {
        let qty = self.cart.entry(id).or_default();
        if add {
            *qty += 1
        } else {
            *qty = qty.saturating_sub(1)
        }
        if *qty == 0 {
            self.cart.remove(&id);
        }
        cx.notify();
    }
    fn row(&self, id: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (name, g, unit, price) = PRODUCTS[id % PRODUCTS.len()];
        let qty = self.cart.get(&id).copied().unwrap_or_default();
        div()
            .id(("product", id))
            .h(px(76.))
            .w_full()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .border_b_1()
            .border_color(rgb(0xe4ebe6))
            .bg(rgb(if qty > 0 { 0xf3faeb } else { 0xffffff }))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0xebf4f0)))
            .on_click(cx.listener(move |s, _, w, cx| {
                w.blur(cx);
                s.change(id, true, cx)
            }))
            .child(
                div()
                    .size(px(42.))
                    .flex_none()
                    .rounded_lg()
                    .bg(rgb(TINT[g]))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_lg()
                    .child(name[..2].to_uppercase()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(div().truncate().child(name))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x60766f))
                            .truncate()
                            .child(format!("#{:06}  ·  {}", id + 1, unit)),
                    ),
            )
            .child(div().text_sm().child(money(price)))
            .when(qty > 0, |r| {
                r.child(
                    div()
                        .id(("minus", id))
                        .size(px(44.))
                        .rounded_full()
                        .bg(rgb(0xe0ece3))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xl()
                        .child("-")
                        .on_click(cx.listener(move |s, _, _, cx| {
                            cx.stop_propagation();
                            s.change(id, false, cx)
                        })),
                )
                .child(qty.to_string())
            })
            .child(
                div()
                    .size(px(44.))
                    .rounded_full()
                    .bg(rgb(INK))
                    .text_color(rgb(LIME))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xl()
                    .child("+"),
            )
    }
}
impl Render for Store {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count: u64 = self.cart.values().sum();
        let total = self
            .cart
            .iter()
            .map(|(id, n)| PRODUCTS[id % PRODUCTS.len()].3 * n)
            .sum();
        let review = self.reviewing;
        let len = if review { self.cart.len() } else { self.rows };
        let mut top = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(INK))
            .text_color(rgb(0xffffff))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xl()
                            .child(if review { "Your basket" } else { "Market" }),
                    )
                    .child(div().text_xs().text_color(rgb(LIME)).child("GPUI")),
            );
        if !review {
            top = top
                .child(
                    div()
                        .flex()
                        .items_center()
                        .bg(rgb(0xffffff))
                        .text_color(rgb(INK))
                        .rounded_lg()
                        .px_2()
                        .h(px(48.))
                        .child(div().flex_1().overflow_hidden().child(self.search.clone()))
                        .child(
                            div()
                                .id("reset")
                                .cursor_pointer()
                                .p_2()
                                .text_sm()
                                .child("Clear")
                                .on_click(cx.listener(|s, _, w, cx| {
                                    s.search.update(cx, |field, cx| field.reset(w, cx))
                                })),
                        ),
                )
                .child(div().flex().gap_1().children(GROUPS.iter().enumerate().map(
                    |(i, name)| {
                        let active = i == self.group;
                        div()
                            .id(("group", i))
                            .flex_1()
                            .h(px(40.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_lg()
                            .cursor_pointer()
                            .text_sm()
                            .bg(rgb(if active { LIME } else { 0x275248 }))
                            .text_color(rgb(if active { INK } else { 0xffffff }))
                            .child(*name)
                            .on_click(cx.listener(move |s, _, w, cx| {
                                w.blur(cx);
                                s.group = i;
                                s.filter(cx)
                            }))
                    },
                )));
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family("IBM Plex Sans")
            .bg(rgb(0xffffff))
            .text_color(rgb(INK))
            .child(top)
            .when(len == 0, |r| {
                r.child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .items_center()
                        .child(if review {
                            "Your basket is empty"
                        } else {
                            "No products found"
                        }),
                )
            })
            .when(len > 0, |r| {
                r.child(
                    uniform_list(
                        "products",
                        len,
                        cx.processor(move |s, range: std::ops::Range<usize>, _, cx| {
                            if !review && len >= 10000 && range.end + 40 >= len && s.rows == len {
                                s.rows += 10000;
                                cx.notify();
                            }
                            if review {
                                return s
                                    .cart
                                    .keys()
                                    .skip(range.start)
                                    .take(range.len())
                                    .map(|&id| s.row(id, cx))
                                    .collect::<Vec<_>>();
                            }
                            let period = s.matches.len();
                            range
                                .map(|i| {
                                    s.row(s.matches[i % period] + (i / period) * PRODUCTS.len(), cx)
                                })
                                .collect()
                        }),
                    )
                    .track_scroll(&self.scroll)
                    .flex_1()
                    .min_h_0(),
                )
            })
            .child(
                div()
                    .flex_none()
                    .p_3()
                    .flex()
                    .gap_2()
                    .bg(rgb(INK))
                    .when(review, |r| {
                        r.child(
                            div()
                                .id("empty")
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .px_2()
                                .text_color(rgb(0xffffff))
                                .child("Empty")
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.cart.clear();
                                    cx.notify()
                                })),
                        )
                    })
                    .child(
                        div()
                            .id("basket")
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_between()
                            .rounded_lg()
                            .h(px(52.))
                            .px_4()
                            .cursor_pointer()
                            .bg(rgb(LIME))
                            .child(format!(
                                "{}  ·  {count}",
                                if review {
                                    "Back to products"
                                } else {
                                    "View basket"
                                }
                            ))
                            .child(money(total))
                            .on_click(cx.listener(|s, _, w, cx| {
                                w.blur(cx);
                                s.reviewing = !s.reviewing;
                                s.scroll = UniformListScrollHandle::new();
                                cx.notify()
                            })),
                    ),
            )
    }
}
#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx| {
        // GPUI's canvas cannot use CSS or system fonts directly.
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../fonts/IBMPlexSans-Regular.ttf"
            ))])
            .expect("load the demo's IBM Plex Sans font");

        input::bind(cx);
        let window = cx.open_window(WindowOptions::default(), |_, cx| cx.new(Store::new));
        cx.spawn(async move |_| {
            let result = window.await;
            if let Some(status) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|doc| doc.get_element_by_id("status"))
            {
                match result {
                    Ok(_) => status.remove(),
                    Err(error) => status.set_text_content(Some(&format!("GPUI failed: {error}"))),
                }
            }
        })
        .detach();
    });
}
