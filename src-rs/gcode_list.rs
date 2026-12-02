//! Virtualized, read-only source listing synchronized with the playback cursor.
use super::tr;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};
use std::ops::Range;

pub(super) struct CommandList {
    lines: Vec<Range<usize>>,
    max_bytes: usize,
    pub(super) follow: bool,
    pub(super) japanese: bool,
    offset: f32,
    #[cfg(test)]
    pub(super) viewport: Rect,
    #[cfg(test)]
    pub(super) visible: Range<usize>,
    #[cfg(test)]
    pub(super) highlight: Option<Rect>,
}
impl CommandList {
    pub(super) fn new(gcode: &str) -> Self {
        let mut start = 0;
        let mut max_bytes = 0;
        let lines = gcode
            .split_inclusive('\n')
            .map(|raw| {
                let line = raw.trim_end_matches(['\r', '\n']);
                let range = start..start + line.len();
                start += raw.len();
                max_bytes = max_bytes.max(line.len());
                range
            })
            .collect();
        Self {
            lines,
            max_bytes,
            follow: true,
            japanese: false,
            offset: 0.,
            #[cfg(test)]
            viewport: Rect::NOTHING,
            #[cfg(test)]
            visible: 0..0,
            #[cfg(test)]
            highlight: None,
        }
    }

    pub(super) fn len(&self) -> usize {
        self.lines.len()
    }

    pub(super) fn source<'a>(&self, text: &'a str, line: usize) -> &'a str {
        &text[self.lines[line - 1].clone()]
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        gcode: &str,
        current: Option<usize>,
        accent: Color32,
        playing: bool,
        height: f32,
    ) -> Option<usize> {
        let mut selected = None;
        let top = ui.cursor().top();
        ui.horizontal_wrapped(|ui| {
            ui.strong("G-code");
            ui.weak(current.map_or_else(
                || {
                    if self.japanese {
                        format!("{} 行", self.lines.len())
                    } else {
                        format!("{} lines", self.lines.len())
                    }
                },
                |line| format!("{} / {}", line + 1, self.lines.len()),
            ));
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.follow, tr(self.japanese, "Follow playback"));
            if ui
                .add_enabled(
                    !self.follow,
                    egui::Button::new(tr(self.japanese, "Resume follow")).small(),
                )
                .clicked()
            {
                self.follow = true;
            }
        });
        let available = Rect::from_min_size(
            ui.cursor().min,
            Vec2::new(
                ui.available_width(),
                (height - (ui.cursor().top() - top)).max(60.),
            ),
        );
        // Yield before scrolling this frame, so the viewer never fights the wheel or scrollbar.
        // Clicking the listing also leaves it in browse mode; playback itself keeps running.
        let manual = ui.rect_contains_pointer(available)
            && ui.input(|i| i.raw_scroll_delta != Vec2::ZERO || i.pointer.primary_down());
        if manual {
            self.follow = false;
        }
        let font = FontId::monospace(13.);
        let row_height = ui.fonts(|f| f.row_height(&font)).max(16.) + 4.;
        // Solid scrollbars give a stable viewport height, including on the first frame.
        let scroll_style = egui::style::ScrollStyle::solid();
        let bar_width =
            scroll_style.bar_width + scroll_style.bar_inner_margin + scroll_style.bar_outer_margin;
        let view_height = (available.height() - bar_width).max(1.);
        if self.follow
            && let Some(line) = current
        {
            let target = ((line as f32 + 0.5) * row_height - view_height * 0.5).clamp(
                0.,
                (self.lines.len() as f32 * row_height - view_height).max(0.),
            );
            let delta = target - self.offset;
            // Seeking, resuming, and high-speed jumps must show the actual command immediately.
            if !playing || delta.abs() > view_height * 0.5 || delta.abs() < 0.5 {
                self.offset = target;
            } else {
                let dt = ui.input(|i| i.stable_dt).clamp(0., 0.1);
                self.offset += delta * (1. - (-18. * dt).exp());
                ui.ctx().request_repaint();
            }
        }
        let digits = self.lines.len().max(1).ilog10() as usize + 1;
        let char_width = ui.fonts(|f| f.glyph_width(&font, '0'));
        let gutter = (digits + 3) as f32 * char_width;
        let content_width =
            (gutter + self.max_bytes as f32 * char_width + 12.).max(available.width() - bar_width);
        #[cfg(test)]
        {
            self.highlight = None;
        }
        let output = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                ui.spacing_mut().scroll = scroll_style;
                ui.painter()
                    .rect_filled(available, 3., ui.visuals().extreme_bg_color);
                egui::ScrollArea::both()
                    .id_salt("gcode_live_listing")
                    .max_height(available.height())
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .scroll_source(egui::scroll_area::ScrollSource {
                        drag: false,
                        ..Default::default()
                    })
                    .vertical_scroll_offset(self.offset)
                    .show_rows(ui, row_height, self.lines.len(), |ui, rows| {
                        #[cfg(test)]
                        {
                            self.visible = rows.clone();
                        }
                        for row in rows {
                            let (rect, response) = ui.allocate_exact_size(
                                Vec2::new(content_width, row_height),
                                Sense::click(),
                            );
                            if response.clicked() {
                                selected = Some(row + 1);
                            }
                            let active = current == Some(row);
                            if active {
                                ui.painter()
                                    .rect_filled(rect, 0., accent.gamma_multiply(0.23));
                                ui.painter().rect_filled(
                                    Rect::from_min_size(rect.min, Vec2::new(3., rect.height())),
                                    0.,
                                    accent,
                                );
                                #[cfg(test)]
                                {
                                    self.highlight = Some(rect.intersect(ui.clip_rect()));
                                }
                            }
                            ui.painter().text(
                                Pos2::new(rect.left() + gutter - char_width, rect.center().y),
                                Align2::RIGHT_CENTER,
                                (row + 1).to_string(),
                                font.clone(),
                                if active {
                                    accent
                                } else {
                                    ui.visuals().weak_text_color()
                                },
                            );
                            ui.painter().text(
                                Pos2::new(rect.left() + gutter, rect.center().y),
                                Align2::LEFT_CENTER,
                                &gcode[self.lines[row].clone()],
                                font.clone(),
                                if active {
                                    Color32::WHITE
                                } else if gcode[self.lines[row].clone()]
                                    .trim_start()
                                    .starts_with(';')
                                {
                                    crate::cyber::MUTED
                                } else {
                                    crate::cyber::TEXT
                                },
                            );
                        }
                    })
            })
            .inner;
        self.offset = output.state.offset.y;
        #[cfg(test)]
        {
            self.viewport = output.inner_rect;
        }
        selected
    }
}
