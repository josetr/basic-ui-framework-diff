#[path = "../../market.rs"]
mod market;
use eframe::egui::*;
use market::*;
use wasm_bindgen::prelude::*;
#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    let canvas = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("canvas")
        .unwrap()
        .dyn_into()?;
    eframe::WebRunner::new()
        .start(
            canvas,
            Default::default(),
            Box::new(|cc| {
                let mut fonts = FontDefinitions::default();
                fonts.font_data.insert(
                    "plex".into(),
                    FontData::from_static(include_bytes!("../static/IBMPlexSans-Regular.ttf"))
                        .into(),
                );
                fonts
                    .families
                    .get_mut(&FontFamily::Proportional)
                    .unwrap()
                    .insert(0, "plex".into());
                cc.egui_ctx.set_fonts(fonts);
                cc.egui_ctx.set_visuals(Visuals::light());
                let mut m = Market::default();
                m.reset();
                Ok(Box::new(m))
            }),
        )
        .await
}
fn c(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn label(ui: &Ui, x: f32, y: f32, a: Align2, s: impl ToString, size: f32, color: Color32) {
    ui.painter()
        .text(pos2(x, y), a, s, FontId::proportional(size), color);
}
impl eframe::App for Market {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        use Align2 as A;
        let (ink, lime, white) = (c(0x143c34), c(0xd4fa85), Color32::WHITE);
        let (w, h) = (ui.max_rect().width(), ui.max_rect().height());
        let top = if self.review { 64. } else { 176. };
        ui.painter().rect_filled(ui.max_rect(), 0, ink);
        label(
            ui,
            16.,
            32.,
            A::LEFT_CENTER,
            if self.review { "Your basket" } else { "Market" },
            20.,
            white,
        );
        let mut reset = false;
        if self.review {
            label(ui, w - 16., 32., A::RIGHT_CENTER, "Empty", 16., lime);
            if ui
                .interact(
                    rect(w - 90., 0., 90., 60.),
                    Id::unique("empty"),
                    Sense::click(),
                )
                .clicked()
            {
                self.cart.clear();
                reset = true
            }
        } else {
            label(ui, w - 16., 32., A::RIGHT_CENTER, "EGUI", 13., lime);
            ui.painter()
                .rect_filled(rect(16., 60., w - 32., 48.), 10, white);
            reset |= ui
                .put(
                    rect(26., 60., w - 108., 48.),
                    TextEdit::singleline(&mut self.query)
                        .font(FontId::proportional(16.))
                        .frame(Frame::NONE)
                        .align(A::LEFT_CENTER)
                        .hint_text("Search products or SKU"),
                )
                .changed();
            if !self.query.is_empty() {
                label(ui, w - 28., 84., A::RIGHT_CENTER, "Clear", 14., ink);
                if ui
                    .interact(
                        rect(w - 80., 60., 64., 48.),
                        Id::unique("clear"),
                        Sense::click(),
                    )
                    .clicked()
                {
                    self.query.clear();
                    reset = true
                }
            }
            for (i, g) in GROUPS.iter().enumerate() {
                let width = (w - 48.) / 5.;
                let r = rect(16. + i as f32 * (width + 4.), 120., width, 40.);
                let active = i == self.group;
                ui.painter()
                    .rect_filled(r, 9, if active { lime } else { c(0x275248) });
                label(
                    ui,
                    r.center().x,
                    140.,
                    A::CENTER_CENTER,
                    g,
                    14.,
                    if active { ink } else { white },
                );
                if ui
                    .interact(r, Id::unique(("group", i)), Sense::click())
                    .clicked()
                {
                    self.group = i;
                    reset = true
                }
            }
        }
        let f = rect(12., h - 64., w - 24., 52.);
        ui.painter().rect_filled(f, 12, lime);
        let (title, total) = self.footer();
        label(ui, 28., f.center().y, A::LEFT_CENTER, title, 16., ink);
        label(ui, w - 28., f.center().y, A::RIGHT_CENTER, total, 16., ink);
        if ui
            .interact(f, Id::unique("review"), Sense::click())
            .clicked()
        {
            self.review = !self.review;
            self.reset();
            ui.ctx().request_repaint();
            return;
        }
        let body = rect(0., top, w, (h - top - 76.).max(1.));
        ui.painter().rect_filled(body, 0, white);
        if reset {
            self.reset()
        }
        if self.len == 0 {
            label(
                ui,
                w / 2.,
                top + 40.,
                A::CENTER_CENTER,
                if self.review {
                    "Your basket is empty"
                } else {
                    "No products found"
                },
                16.,
                ink,
            )
        }
        let mut action = None;
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ui.set_clip_rect(body);
            ui.spacing_mut().item_spacing.y = 0.;
            let mut scroll = ScrollArea::vertical()
                .scroll_source(scroll_area::ScrollSource::ALL)
                .id_salt(self.review)
                .auto_shrink(false);
            if reset {
                scroll = scroll.vertical_scroll_offset(0.)
            }
            scroll.show_rows(ui, 76., self.len, |ui, range| {
                self.grow(range.end);
                for i in range {
                    let id = self.id(i);
                    let (name, g, unit, price) = PRODUCTS[id % PRODUCTS.len()];
                    let n = self.cart.get(&id).copied().unwrap_or(0);
                    let (r, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 76.), Sense::click());
                    let y = r.center().y;
                    let x = w - 38.;
                    let p = ui.painter();
                    if n > 0 {
                        p.rect_filled(r, 0, c(0xf1fae8));
                        p.circle_filled(pos2(x - 84., y), 22., white);
                        label(ui, x - 84., y, A::CENTER_CENTER, "−", 22., ink);
                        label(ui, x - 42., y, A::CENTER_CENTER, n, 16., ink)
                    }
                    p.rect_filled(rect(0., y + 37., w, 1.), 0, c(0xe4ebe6));
                    p.rect_filled(rect(16., y - 21., 42., 42.), 10, c(TINT[g]));
                    label(
                        ui,
                        37.,
                        y,
                        A::CENTER_CENTER,
                        name[..2].to_uppercase(),
                        14.,
                        ink,
                    );
                    let right = if n > 0 { x - 114. } else { x - 32. };
                    p.with_clip_rect(rect(70., y - 30., (right - 120.).max(0.), 60.))
                        .text(
                            pos2(70., y - 10.),
                            A::LEFT_CENTER,
                            name,
                            FontId::proportional(16.),
                            ink,
                        );
                    label(
                        ui,
                        70.,
                        y + 12.,
                        A::LEFT_CENTER,
                        format!("#{:06} · {unit}", id + 1),
                        12.,
                        c(0x60766f),
                    );
                    label(ui, right, y, A::RIGHT_CENTER, money(price), 15., ink);
                    p.circle_filled(pos2(x, y), 22., ink);
                    label(ui, x, y, A::CENTER_CENTER, "+", 22., lime);
                    if response.clicked() {
                        action = Some((
                            id,
                            n == 0
                                || (response.interact_pointer_pos().unwrap_or_default().x - x
                                    + 84.)
                                    .abs()
                                    > 23.,
                        ))
                    }
                }
            });
        });
        if let Some((id, add)) = action {
            self.change(id, add);
            ui.ctx().request_repaint()
        }
    }
}
