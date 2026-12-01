//! Presentation-only neon controls. Never changes artwork, machine settings or playback time.
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

pub const CYAN: Color32 = Color32::from_rgb(64, 239, 255);
pub const MAGENTA: Color32 = Color32::from_rgb(255, 77, 173);
pub const YELLOW: Color32 = Color32::from_rgb(225, 255, 112);
pub const BACKGROUND: Color32 = Color32::from_rgb(7, 11, 22);
pub const PANEL: Color32 = Color32::from_rgb(13, 19, 34);
pub const EDGE: Color32 = Color32::from_rgb(40, 64, 88);
pub const MUTED: Color32 = Color32::from_rgb(149, 173, 194);
pub const TEXT: Color32 = Color32::from_rgb(224, 238, 248);

pub fn install(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = BACKGROUND;
    v.faint_bg_color = Color32::from_rgb(19, 29, 46);
    v.code_bg_color = BACKGROUND;
    v.weak_text_color = Some(MUTED);
    v.selection.bg_fill = Color32::from_rgb(22, 66, 81);
    v.selection.stroke = Stroke::new(1.5_f32, CYAN);
    v.hyperlink_color = CYAN;
    v.warn_fg_color = YELLOW;
    v.error_fg_color = MAGENTA;
    v.window_stroke = Stroke::new(1.0_f32, EDGE);
    v.window_corner_radius = 3.into();
    v.menu_corner_radius = 2.into();
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 5],
        blur: 24,
        spread: 2,
        color: Color32::from_black_alpha(120),
    };
    v.slider_trailing_fill = true;
    for widget in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        widget.corner_radius = 2.into();
        widget.fg_stroke = Stroke::new(1.0_f32, TEXT);
        widget.bg_stroke = Stroke::new(1.0_f32, EDGE);
        widget.expansion = 0.;
    }
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.inactive.bg_fill = Color32::from_rgb(21, 31, 49);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(21, 31, 49);
    v.widgets.hovered.bg_fill = Color32::from_rgb(24, 55, 72);
    v.widgets.hovered.weak_bg_fill = v.widgets.hovered.bg_fill;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, CYAN);
    v.widgets.active.bg_fill = Color32::from_rgb(62, 28, 61);
    v.widgets.active.weak_bg_fill = v.widgets.active.bg_fill;
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, MAGENTA);
    v.widgets.open = v.widgets.hovered;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8., 7.);
        s.spacing.button_padding = Vec2::new(10., 5.);
        s.spacing.interact_size.y = 27.;
        s.animation_time = 0.16;
        s.text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(21.));
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(13.));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.));
    });
}

pub fn motion_enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cyber_motion")))
        .unwrap_or(true)
}

fn phase(ctx: &egui::Context) -> f32 {
    if motion_enabled(ctx) && ctx.input(|i| i.focused) {
        // Only small decorations animate. Stop background redraws when unfocused.
        ctx.request_repaint_after(std::time::Duration::from_millis(80));
        ctx.input(|i| (i.time * 0.12).fract() as f32)
    } else {
        0.25
    }
}

pub fn glow_line(p: &egui::Painter, points: [Pos2; 2], color: Color32) {
    p.line_segment(points, Stroke::new(7.0_f32, color.gamma_multiply(0.06)));
    p.line_segment(points, Stroke::new(3.0_f32, color.gamma_multiply(0.14)));
    p.line_segment(points, Stroke::new(1.0_f32, color));
}

pub fn brand(ui: &mut egui::Ui) {
    let t = phase(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.), Sense::hover());
    let p = ui.painter();
    let top = rect.left_top() + Vec2::new(0., 1.);
    glow_line(p, [top, top + Vec2::new(rect.width() * 0.7, 0.)], CYAN);
    glow_line(
        p,
        [
            top + Vec2::new(rect.width() * 0.7 + 8., 0.),
            rect.right_top() + Vec2::new(0., 1.),
        ],
        MAGENTA,
    );
    let c = rect.left_center() + Vec2::new(22., 3.);
    let emblem = vec![
        c + Vec2::new(-14., -9.),
        c + Vec2::new(5., -9.),
        c + Vec2::new(14., 0.),
        c + Vec2::new(0., 14.),
        c + Vec2::new(-14., 0.),
        c + Vec2::new(-14., -9.),
    ];
    p.add(egui::Shape::line(emblem, Stroke::new(1.5_f32, CYAN)));
    glow_line(p, [c + Vec2::new(-6., 5.), c + Vec2::new(7., -8.)], MAGENTA);
    p.circle_filled(c + Vec2::new(-6., 5.), 2., YELLOW);
    p.text(
        rect.left_top() + Vec2::new(49., 10.),
        egui::Align2::LEFT_TOP,
        "Penplot-Gcoder",
        FontId::proportional(23.),
        TEXT,
    );
    p.text(
        rect.left_top() + Vec2::new(50., 35.),
        egui::Align2::LEFT_TOP,
        "VECTOR / MOTION STUDIO",
        FontId::monospace(9.),
        CYAN,
    );
    if rect.width() > 600. {
        p.text(
            rect.right_top() + Vec2::new(-12., 12.),
            egui::Align2::RIGHT_TOP,
            concat!("STUDIO  //  v", env!("CARGO_PKG_VERSION")),
            FontId::monospace(11.),
            MUTED,
        );
        let r = Rect::from_min_size(
            rect.right_bottom() + Vec2::new(-140., -13.),
            Vec2::new(128., 3.),
        );
        p.rect_filled(r, 0., EDGE);
        let x = r.left() + t * (r.width() - 24.);
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, r.top()), Vec2::new(24., 3.)),
            0.,
            CYAN,
        );
    }
}

pub fn motion_control(ui: &mut egui::Ui, japanese: bool) {
    let mut enabled = motion_enabled(ui.ctx());
    if ui
        .checkbox(&mut enabled, if japanese { "演出" } else { "Motion FX" })
        .on_hover_text(if japanese {
            "発光アニメーションの切り替え。G-codeの再生と出力には影響しません。"
        } else {
            "Decorative animation only. Playback and exported G-code stay unchanged."
        })
        .changed()
    {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new("cyber_motion"), enabled));
    }
}

pub fn section(ui: &mut egui::Ui, label: &str) {
    let response = ui.label(
        RichText::new(label)
            .monospace()
            .size(11.)
            .strong()
            .color(CYAN),
    );
    let y = response.rect.center().y;
    let x = response.rect.right() + 10.;
    if x < ui.max_rect().right() {
        ui.painter().line_segment(
            [Pos2::new(x, y), Pos2::new(ui.max_rect().right(), y)],
            Stroke::new(1.0_f32, EDGE),
        );
    }
}

pub fn tab(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let response = ui.add(
        egui::Button::selectable(selected, RichText::new(label).strong())
            .min_size(Vec2::new(72., 30.)),
    );
    if selected {
        glow_line(
            ui.painter(),
            [response.rect.left_bottom(), response.rect.right_bottom()],
            CYAN,
        );
    }
    response
}

pub fn corners(p: &egui::Painter, rect: Rect, color: Color32) {
    for (corner, dx, dy) in [
        (rect.left_top(), 1., 1.),
        (rect.right_top(), -1., 1.),
        (rect.left_bottom(), 1., -1.),
        (rect.right_bottom(), -1., -1.),
    ] {
        p.add(egui::Shape::line(
            vec![
                corner + Vec2::new(0., dy * 13.),
                corner,
                corner + Vec2::new(dx * 20., 0.),
            ],
            Stroke::new(1.5_f32, color),
        ));
    }
}

pub fn stage(p: &egui::Painter, rect: Rect) {
    p.rect_filled(rect, 2., BACKGROUND);
    let grid = Color32::from_rgb(17, 29, 44);
    // Screen-space texture, bounded regardless of paper size or zoom.
    for n in 1..=(rect.width() / 40.).min(120.) as usize {
        let x = rect.left() + n as f32 * 40.;
        p.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(0.5_f32, grid),
        );
    }
    for n in 1..=(rect.height() / 40.).min(100.) as usize {
        let y = rect.top() + n as f32 * 40.;
        p.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(0.5_f32, grid),
        );
    }
    corners(p, rect.shrink(2.), EDGE);
}

pub fn pen_target(p: &egui::Painter, tip: Pos2, moving: bool) {
    let t = if moving { phase(p.ctx()) } else { 0.25 };
    let radius = 11. + (t * std::f32::consts::TAU).sin() * 2.;
    if motion_enabled(p.ctx()) {
        p.circle_stroke(
            tip,
            radius + 3.,
            Stroke::new(5.0_f32, CYAN.gamma_multiply(0.12)),
        );
        p.circle_stroke(tip, radius, Stroke::new(1.0_f32, CYAN));
        for d in [Vec2::X, Vec2::Y] {
            p.line_segment(
                [tip - d * 18., tip - d * 13.],
                Stroke::new(1.0_f32, MAGENTA),
            );
            p.line_segment(
                [tip + d * 13., tip + d * 18.],
                Stroke::new(1.0_f32, MAGENTA),
            );
        }
    }
    p.circle_filled(tip, 4.5, MAGENTA);
    p.circle_stroke(tip, 5., Stroke::new(1.2_f32, Color32::WHITE));
}
