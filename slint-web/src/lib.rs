#[path = "../../market.rs"]
mod market;
use market::*;
use slint::{Color, ComponentHandle, ModelRc, VecModel};
use std::{cell::RefCell, rc::Rc};
slint::slint! {#[edition = "1.19"] export {App,Row} from "src/app.slint";}
struct State {
    m: Market,
    first: usize,
    count: usize,
}
impl State {
    fn draw(&mut self, app: &App) {
        let m = &mut self.m;
        m.grow(self.first + self.count);
        let rows = (self.first..m.len.min(self.first + self.count))
            .map(|i| {
                let id = m.id(i);
                let (name, g, unit, price) = PRODUCTS[id % PRODUCTS.len()];
                Row {
                    id: id as i32,
                    name: name.into(),
                    detail: format!("#{:06} · {unit}", id + 1).into(),
                    price: money(price).into(),
                    letters: name[..2].to_uppercase().into(),
                    tint: Color::from_argb_encoded(0xff000000 | TINT[g]),
                    qty: m.cart.get(&id).copied().unwrap_or_default() as i32,
                }
            })
            .collect::<Vec<_>>();
        app.set_first(self.first as i32);
        app.set_length(m.len as i32);
        app.set_rows(ModelRc::new(VecModel::from(rows)));
        let (footer, total) = m.footer();
        app.set_footer(footer.into());
        app.set_total(total.into());
    }
}
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let app = App::new().unwrap();
    let state = Rc::new(RefCell::new(State {
        m: Market::default(),
        first: 0,
        count: 32,
    }));
    state.borrow_mut().m.reset();
    state.borrow_mut().draw(&app);
    let s = state.clone();
    app.on_update({
        let a = app.as_weak();
        move |q, g, r| {
            let mut s = s.borrow_mut();
            s.m.query = q.to_string();
            s.m.group = g as usize;
            s.m.review = r;
            s.m.reset();
            s.first = 0;
            s.draw(&a.unwrap());
        }
    });
    let s = state.clone();
    app.on_change({
        let a = app.as_weak();
        move |id, add| {
            let mut s = s.borrow_mut();
            if id < 0 {
                s.m.cart.clear();
                s.m.reset();
                s.first = 0
            } else {
                s.m.change(id as usize, add)
            }
            s.draw(&a.unwrap());
        }
    });
    app.on_scroll({
        let a = app.as_weak();
        move |y, h| {
            let mut s = state.borrow_mut();
            let first = ((y / 76.) as usize).saturating_sub(6);
            let count = (h / 76.) as usize + 15;
            if first != s.first || count != s.count {
                s.first = first;
                s.count = count;
                s.draw(&a.unwrap());
            }
        }
    });
    app.run().unwrap();
}
