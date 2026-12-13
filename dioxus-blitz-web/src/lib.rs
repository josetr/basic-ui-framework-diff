use dioxus_native::{Config, build_single_font_ctx};
use wasm_bindgen::prelude::*;

// Winit's browser backend lacks IME support. Mirror touch edits into the same signal.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = configureSearch)]
    fn configure_search(handler: &Closure<dyn FnMut(String)>);
    #[wasm_bindgen(js_namespace = window, js_name = syncSearch)]
    fn sync_search(query: &str, reviewing: bool);
}

const PLEX: &[u8] = include_bytes!("../static/IBMPlexSans-Regular.ttf");

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let font_ctx = build_single_font_ctx(PLEX);
    dioxus_native::launch_cfg(
        app,
        vec![],
        vec![Box::new(Config::new().with_font_ctx(font_ctx))],
    );
}

use dioxus_native::prelude::*;
use std::collections::BTreeMap;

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
fn money(n: u64) -> String {
    format!("${}.{:02}", n / 100, n % 100)
}

const ROW: usize = 76;
const BATCH: usize = 10_000;
const BUFFER: usize = 6;

#[derive(Default)]
struct Market {
    query: String,
    group: usize,
    reviewing: bool,
    cart: BTreeMap<usize, u64>,
    generation: usize,
    offset: usize,
    height: usize,
    limit: usize,
}

impl Market {
    fn reset(&mut self) {
        self.generation += 1;
        self.offset = 0;
        self.limit = BATCH;
    }

    fn change(&mut self, id: usize, add: bool) {
        let n = self.cart.entry(id).or_default();
        if add {
            *n += 1;
        } else {
            *n = n.saturating_sub(1);
        }
        if *n == 0 {
            self.cart.remove(&id);
        }
    }

    // One period of product IDs suffices for the entire filtered catalog.
    fn matches(&self) -> (Vec<usize>, usize) {
        if self.reviewing {
            return (self.cart.keys().copied().collect(), self.cart.len());
        }
        let in_group = |id: usize| self.group == 0 || PRODUCTS[id % PRODUCTS.len()].1 == self.group;
        let q = self.query.trim().to_lowercase();
        if let Ok(sku) = q.trim_start_matches('#').parse::<usize>() {
            return if sku > 0 && in_group(sku - 1) {
                (vec![sku - 1], 1)
            } else {
                (vec![], 0)
            };
        }
        let ids: Vec<_> = (0..PRODUCTS.len())
            .filter(|&i| in_group(i) && PRODUCTS[i].0.to_lowercase().contains(&q))
            .collect();
        let length = if ids.is_empty() { 0 } else { self.limit };
        (ids, length)
    }

    fn window(&self) -> (usize, usize, Vec<usize>) {
        let (ids, len) = self.matches();
        let start = self.offset.saturating_sub(BUFFER).min(len);
        let end = (self.offset + self.height.div_ceil(ROW) + BUFFER + 1).min(len);
        let visible = (start..end)
            .map(|i| ids[i % ids.len()] + i / ids.len() * PRODUCTS.len())
            .collect();
        (len, start, visible)
    }
}

fn viewport_height() -> usize {
    web_sys::window()
        .and_then(|w| w.inner_height().ok()?.as_f64())
        .unwrap_or(900.0) as usize
}

fn app() -> Element {
    let mut state = use_signal(|| Market {
        limit: BATCH,
        height: viewport_height(),
        ..Default::default()
    });
    use_hook(move || {
        let handler = Closure::<dyn FnMut(String)>::new(move |text| {
            let mut s = state.write();
            s.query = text;
            s.reset();
        });
        configure_search(&handler);
        handler.forget();
    });
    let store = state.read();
    sync_search(&store.query, store.reviewing);
    let review = store.reviewing;
    let (len, start, visible) = store.window();
    let count: u64 = store.cart.values().sum();
    let total = money(
        store
            .cart
            .iter()
            .map(|(id, n)| PRODUCTS[id % PRODUCTS.len()].3 * n)
            .sum(),
    );
    let label = if review {
        "Back to products"
    } else {
        "View basket"
    };
    let title = if review { "Your basket" } else { "Market" };
    rsx! {
        style { {include_str!("style.css")} }
        div { class:"market",
        header {
            div {class:"title", h1 {"{title}"} span {"BLITZ"}}
            if !review {
                div {class:"search",
                    input {
                        aria_label:"Search products or SKU",
                        autocomplete:"off", value:"{store.query}",
                        oninput:move |event| {let mut s=state.write(); s.query=event.value();s.reset();}
                    }
                    if store.query.is_empty() { span { class:"hint", "Search products or SKU" } }
                    button { onclick:move |_| {let mut s=state.write();s.query.clear();s.reset();}, "Clear" }
                }
                div {class:"groups",
                    for (i,name) in GROUPS.iter().enumerate() {
                        button { key:"{i}", aria_pressed:store.group==i,
                            onclick:move |_| {let mut s=state.write();s.group=i;s.reset();}, "{name}" }
                    }
                }
            }
        }
        // Remount the Blitz scroll container when the filter or view changes.
        for generation in [store.generation] {
        main {
            key:"{generation}",
            id:"catalog",
            onresize:move |_| {let h=viewport_height(); if state.peek().height!=h {state.write().height=h;}},
            onscroll:move |event| {
                let offset=event.scroll_top().max(0.0) as usize / ROW;
                if offset!=state.peek().offset {
                    let mut s=state.write();
                    s.offset=offset;
                    if len>=BATCH && !s.reviewing && offset+40>=len { s.limit+=BATCH; }
                }
            },
            if len==0 {
                p { if review {"Your basket is empty"} else {"No products found"} }
            } else {
                div {height:format!("{}px",len*ROW),
                    div {height:format!("{}px",start*ROW)}
                    div {
                        for id in visible.iter().copied() {
                            Product {key:"{id}",id,qty:store.cart.get(&id).copied().unwrap_or_default(),state}
                        }
                    }
                }
            }
        }
        }
        footer {
            if review {
                button {class:"empty",onclick:move |_| {let mut s=state.write();s.cart.clear();s.reset();}, "Empty"}
            }
            button {class:"basket",onclick:move |_| {let mut s=state.write();s.reviewing=!review;s.reset();},
                span {"{label}  ·  {count}"} span {"{total}"}
            }
        }
        }
    }
}

#[component]
fn Product(id: usize, qty: u64, mut state: Signal<Market>) -> Element {
    let (name, category, unit, cents) = PRODUCTS[id % PRODUCTS.len()];
    let sku = format!("#{:06}", id + 1);
    let price = money(cents);
    let icon = name[..2].to_uppercase();
    let tint = format!("#{:06x}", TINT[category]);
    rsx! {
        article {class:if qty>0 {"selected"} else {""},height:"{ROW}px",
            button {class:"details",onclick:move |_| state.write().change(id,true),
                span {class:"icon",background:"{tint}","{icon}"}
                span {class:"name","{name}" small {"{sku}  ·  {unit}"}}
                span {class:"price","{price}"}
            }
            if qty>0 {
                button {class:"minus",aria_label:"Remove {name} {sku}",onclick:move |_| state.write().change(id,false),"-"}
                "{qty}"
            }
            button {class:"plus",aria_label:"Add {name} {sku}",onclick:move |_| state.write().change(id,true),"+"}
        }
    }
}
