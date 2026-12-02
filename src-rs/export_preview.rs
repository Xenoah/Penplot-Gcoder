//! Read-only inspection and playback of the commands we actually emitted.
use crate::cyber;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use penplot::{Output, Point, Profile};
use std::path::PathBuf;
use std::sync::Arc;
#[path = "gcode_list.rs"]
mod command_list;
#[path = "machine_commands.rs"]
mod machine_commands;
use machine_commands::MachineCommands;
#[path = "gcode_playback.rs"]
mod playback;
use command_list::CommandList;
pub(super) use playback::{Kind, Simulation};
use playback::{Player, Position};

pub(super) fn tr(japanese: bool, text: &'static str) -> &'static str {
    if !japanese {
        return text;
    }
    match text {
        "P1S layout-only: measure the removable holder, fitting station, contact and clearance Z, then confirm the P1S setup." => {
            "P1S：着脱式ホルダーの外形、装着位置、接触・退避Zを実測して設定してください。未校正時は経路確認とSVG保存ができます。"
        }
        "P1S: check the 256 mm front-left bed, Z limits, tip offset, holder envelope and 10 mm gauge heights." => {
            "P1S：左手前原点・256 mm角のベッド、XY補正、ホルダー外形、10 mmゲージの高さと退避Zを確認してください。"
        }
        "P1S layout-only: verify bare-head homing, manual pauses and holder clearance on this firmware and mount." => {
            "P1S：このファームウェアでの未装着HOME、手動停止、ホルダー着脱時の干渉を確認してください。"
        }
        "Export P1S .gcode.3mf…" => "P1S用 .gcode.3mf を保存…",
        "Last pause: fit holder" => "直近の停止指令：ホルダー装着",
        "Last pause: remove holder" => "直近の停止指令：ホルダー取り外し",
        "Enter measured Draw Z and Clearance Z before exporting for Voxelab Aries." => {
            "Aries：プリンター設定で実測した描画Zと退避Zを入力すると、G-CODE生成が使えます。"
        }
        "Layout route preview - no G-code" => "レイアウト経路プレビュー（G-codeなし）",
        "Exported plot G-code" => "保存済み描画G-code",
        "Generated plot G-code" => "生成済み描画G-code",
        "Unknown" => "不明",
        "Up" => "上げ",
        "Down" => "下げ",
        "Intermediate Z" => "中間Z",
        "Command targets at line" => "指令状態・行",
        "Command state unavailable" => "未対応の指令・状態不明",
        "No machine commands to inspect" => "機械指令なし",
        "Pen target" => "ペン目標",
        "Print fan" => "造形ファン",
        "Nozzle target" => "ノズル目標",
        "Bed target" => "ベッド目標",
        "Last home/park command" => "直近の原点復帰・退避指令",
        "Absolute XYZ" => "絶対座標",
        "Motors" => "モーター",
        "Preset" => "設定",
        "Home" => "原点復帰",
        "Park" => "終了退避",
        "Planner preamble" => "開始指令",
        "File commands only. Unknown means no established target. No live printer connection." => {
            "ファイルに記録された指令です。指令から判定できない項目は不明と表示します。実機との通信は行いません。"
        }
        "Pause" => "一時停止",
        "Play" => "再生",
        "Start" => "先頭",
        "End" => "末尾",
        "Draw" => "描画",
        "Travel" => "空走",
        "Lift" => "上昇",
        "Lower" => "下降",
        "Dwell" => "待機",
        "Line" => "行",
        "Path" => "経路",
        "Paper" => "紙上",
        "mm draw" => "mm 描画",
        "mm travel" => "mm 空走",
        "playback" => "再生時間",
        "pen-down" => "描画区間",
        "pen-up XY segments" => "空走XY区間",
        "Snapshot of earlier commands. Current workspace changes are not shown here." => {
            "以前のスナップショットです。現在の編集内容は反映されていません。"
        }
        "Layout route (illustrative)" => "レイアウト経路（模式表示）",
        "Generated plot" => "生成済み描画",
        "Layout only: configured speeds and 3 mm illustrative lifts. Not machine height or run time. No machine G-code." => {
            "レイアウト専用：設定速度・リフト3 mmの模式表示です。実機の高さ・加工時間ではありません。G-codeの生成・出力はできません。"
        }
        "Commanded motion + dwell. Initial XY/Z, homing/setup/parking, acceleration and firmware limits are not simulated; no collision check." => {
            "指令移動と待機を再生します。開始位置不明のXY／Z移動、原点復帰・開始／終了動作、加減速、ファームウェアの制限、干渉判定は再現しません。"
        }
        "Reset view" => "表示をリセット",
        "Ctrl/Cmd+wheel or pinch: zoom · Wheel: scroll · Drag: pan" => {
            "Ctrl/Cmd＋ホイール・ピンチ：ズーム／ホイール：スクロール／ドラッグ：移動"
        }
        "Z exaggeration" => "Z表示倍率",
        "Show pen-up moves" => "空走を表示",
        "Orange: pen up" => "オレンジ：ペン上げ",
        "Show G-code text" => "G-code一覧を表示",
        "Copy entire file" => "コード全文をコピー",
        "3D layout - illustrative lifts" => "3Dレイアウト（模式リフト）",
        "3D commanded XYZ" => "3D 指令XYZ",
        "Follow playback" => "再生に追従",
        "Resume follow" => "追従を再開",
        "G-code Preview" => "G-codeプレビュー",
        "Back to Edit" => "Editへ戻る",
        "Preview layout route" => "レイアウト経路を確認",
        "Review layout route" => "レイアウト経路を表示",
        "Layout preview only. Machine G-code export is still blocked." => {
            "レイアウト確認専用です。実機用G-codeの出力は制限されています。"
        }
        "Preview the ordered layout route when planning finishes. Machine commands remain unavailable." => {
            "経路計算後に順序を確認できます。実機用の命令は生成しません。"
        }
        "Import or draw artwork, then click Generate G-code." => {
            "図面の取り込み・編集後に「G-CODE生成」を押してください。"
        }
        "Review the generated commands here, then use Export G-code. Edits require a new generation." => {
            "ここで生成結果を確認してから「G-codeを書き出す」へ進みます。編集後は再生成が必要です。"
        }
        "Regenerate G-code" => "G-CODE生成",
        "Generate G-code" => "G-CODE生成",
        "Review G-code" => "G-codeを確認",
        "Export G-code…" => "G-codeを書き出す…",
        "Changed — regenerate before export" => "変更あり：書き出す前に再生成してください",
        "Unsupported G-code: playback unavailable at line" => {
            "未対応のG-codeのため再生できません。該当行："
        }
        _ => text,
    }
}

const TRAVEL: Color32 = Color32::from_rgb(209, 104, 20);

#[derive(Clone, Copy, Debug)]
struct View {
    zoom: f32,
    shift: Vec2,
}
impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.,
            shift: Vec2::ZERO,
        }
    }
}
impl View {
    fn screen(self, point: Pos2, rect: Rect) -> Pos2 {
        rect.center() + (point - rect.center()) * self.zoom + self.shift
    }
    fn zoom_at(&mut self, pointer: Pos2, rect: Rect, delta: f32) {
        let zoom = (self.zoom * (delta / 450.).exp()).clamp(0.25, 32.);
        self.shift =
            pointer - rect.center() - (pointer - rect.center() - self.shift) * (zoom / self.zoom);
        self.zoom = zoom;
    }
}

/// Continuous world-space paths cached once; no segment is sampled away.
struct RoutePath {
    first_move: usize,
    points: Vec<Position>,
    kind: Kind,
    color: Color32,
}
fn route_paths(simulation: &Simulation) -> Vec<RoutePath> {
    let mut paths: Vec<RoutePath> = Vec::new();
    for (index, m) in simulation.moves.iter().enumerate() {
        if m.kind == Kind::Dwell {
            continue;
        }
        if let Some(last) = paths.last_mut()
            && last.first_move + last.points.len() - 1 == index
            && last.kind == m.kind
            && last.color == m.color
            && last.points.last() == Some(&m.from)
        {
            last.points.push(m.to);
        } else {
            paths.push(RoutePath {
                first_move: index,
                points: vec![m.from, m.to],
                kind: m.kind,
                color: m.color,
            });
        }
    }
    paths
}

/// Exact time overlaps per phase, preserving total phase area at any resolution.
fn timeline_bins(simulation: &Simulation, resolution: usize) -> Vec<[f64; 5]> {
    if simulation.duration <= 0. || resolution == 0 {
        return Vec::new();
    }
    let mut bins = vec![[0.; 5]; resolution];
    let width = simulation.duration / resolution as f64;
    for m in &simulation.moves {
        let first = ((m.begin / width).floor() as usize).min(resolution - 1);
        let end = ((m.end / width).ceil() as usize).min(resolution);
        let phase = Kind::ALL.iter().position(|&k| k == m.kind).unwrap();
        for (index, bin) in bins.iter_mut().enumerate().take(end).skip(first) {
            let overlap =
                (m.end.min((index + 1) as f64 * width) - m.begin.max(index as f64 * width)).max(0.);
            bin[phase] += overlap;
        }
    }
    bins
}

pub(crate) struct ExportInspection {
    pub(crate) path: Option<PathBuf>,
    pub(crate) revision: u64,
    pub(crate) commands: Arc<Output>,
    pub(crate) layout_only: bool,
    pub(crate) japanese: bool,
    simulation: Simulation,
    route_paths: Vec<RoutePath>,
    timeline: Vec<[f64; 5]>,
    player: Player,
    view: View,
    isometric: bool,
    z_exaggeration: f64,
    show_travel: bool,
    show_commands: bool,
    command_list: CommandList,
    machine: MachineCommands,
    selected_line: Option<usize>,
    #[cfg(test)]
    canvas_rect: Rect,
    #[cfg(test)]
    timeline_rect: Rect,
}
impl ExportInspection {
    pub(crate) fn new(
        path: Option<PathBuf>,
        revision: u64,
        commands: Arc<Output>,
        profile: &Profile,
    ) -> Self {
        let simulation = Simulation::from_commands(&commands.gcode, profile);
        let machine = MachineCommands::new(
            profile,
            simulation
                .unsupported_line
                .is_none()
                .then_some(commands.gcode.as_str()),
        );
        let player = Player::new(simulation.duration);
        let command_list = CommandList::new(&commands.gcode);
        Self {
            path,
            revision,
            commands,
            layout_only: false,
            japanese: false,
            timeline: timeline_bins(&simulation, 2000),
            route_paths: route_paths(&simulation),
            simulation,
            player,
            view: View::default(),
            isometric: false,
            z_exaggeration: 3.,
            show_travel: false,
            show_commands: true,
            command_list,
            machine,
            selected_line: None,
            #[cfg(test)]
            canvas_rect: Rect::NOTHING,
            #[cfg(test)]
            timeline_rect: Rect::NOTHING,
        }
    }
    pub(crate) fn from_layout(
        revision: u64,
        strokes: &[penplot::Stroke],
        profile: &Profile,
    ) -> Self {
        let simulation = Simulation::from_layout(strokes, profile);
        let distance = |kind| {
            simulation
                .moves
                .iter()
                .filter(|m| m.kind == kind)
                .map(|m| ((m.to.x - m.from.x).powi(2) + (m.to.y - m.from.y).powi(2)).sqrt())
                .sum()
        };
        let empty = Arc::new(Output {
            gcode: String::new(),
            draw_mm: distance(Kind::Draw),
            travel_mm: distance(Kind::Travel),
            curved_travel: Vec::new(),
            seconds: 0.,
        });
        let mut result = Self::new(None, revision, empty, profile);
        result.player = Player::new(simulation.duration);
        result.timeline = timeline_bins(&simulation, 2000);
        result.route_paths = route_paths(&simulation);
        result.simulation = simulation;
        result.layout_only = true;
        result.show_commands = false;
        result.show_travel = true;
        result
    }
    pub(crate) fn title(&self) -> &'static str {
        if self.layout_only {
            return tr(self.japanese, "Layout route preview - no G-code");
        }
        if self.path.is_some() {
            tr(self.japanese, "Exported plot G-code")
        } else {
            tr(self.japanese, "Generated plot G-code")
        }
    }

    fn cursor_line(&self) -> Option<usize> {
        if self.layout_only || self.command_list.len() == 0 {
            return None;
        }
        self.selected_line.or_else(|| {
            if self.player.time >= self.simulation.duration {
                Some(self.command_list.len())
            } else {
                self.simulation.current(self.player.time).map(|m| m.line)
            }
        })
    }

    fn select_line(&mut self, line: usize) {
        let moves = &self.simulation.moves;
        let index = moves.partition_point(|m| m.line < line);
        let time = moves
            .get(index)
            .map_or(self.simulation.duration, |m| m.begin);
        self.player.seek(time, self.simulation.duration);
        self.selected_line = Some(line);
    }

    pub(crate) fn pause(&mut self) {
        self.player.playing = false;
    }

    pub(crate) fn playback_controls(&mut self, ui: &mut egui::Ui) {
        if let Some(line) = self.simulation.unsupported_line {
            self.pause();
            ui.colored_label(
                Color32::YELLOW,
                format!(
                    "{} {line}",
                    tr(
                        self.japanese,
                        "Unsupported G-code: playback unavailable at line"
                    )
                ),
            );
            return;
        }
        let duration = self.simulation.duration;
        self.player
            .advance(f64::from(ui.input(|i| i.stable_dt)), duration);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    duration > 0.,
                    egui::Button::new(if self.player.playing {
                        tr(self.japanese, "Pause")
                    } else {
                        tr(self.japanese, "Play")
                    }),
                )
                .clicked()
            {
                self.selected_line = None;
                self.player.toggle(duration);
            }
            if ui.button(tr(self.japanese, "Start")).clicked() {
                self.player.seek(0., duration);
                self.selected_line =
                    (!self.layout_only && self.command_list.len() > 0).then_some(1);
            }
            if ui.button(tr(self.japanese, "End")).clicked() {
                self.selected_line = None;
                self.player.seek(duration, duration);
            }
            egui::ComboBox::from_id_salt("gcode_playback_speed")
                .width(65.)
                .selected_text(format!("{}×", self.player.speed))
                .show_ui(ui, |ui| {
                    for speed in [0.25, 0.5, 1., 2., 5., 10., 25., 100.] {
                        ui.selectable_value(&mut self.player.speed, speed, format!("{speed}×"));
                    }
                });
            if ui
                .add(
                    egui::Slider::new(&mut self.player.time, 0.0..=duration)
                        // Display rounding must not turn each playback frame into a seek.
                        .clamping(egui::SliderClamping::Edits)
                        .fixed_decimals(2)
                        .text("s"),
                )
                .changed()
            {
                self.selected_line = None;
                self.pause();
            }
            ui.label(format!("/ {}", format_duration(duration)));
            for kind in Kind::ALL {
                ui.colored_label(kind.timeline_color(), kind.label(self.japanese));
            }
        });
        let (response, painter) = ui.allocate_painter(
            Vec2::new(ui.available_width(), 20.),
            Sense::click_and_drag(),
        );
        let rect = response.rect;
        #[cfg(test)]
        {
            self.timeline_rect = rect;
        }
        let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        painter.rect_filled(rect, 0., cyber::BACKGROUND);
        if duration > 0. {
            let bin_width = duration / self.timeline.len().max(1) as f64;
            for (index, bin) in self.timeline.iter().enumerate() {
                let left = rect.left() + rect.width() * index as f32 / self.timeline.len() as f32;
                let right =
                    rect.left() + rect.width() * (index + 1) as f32 / self.timeline.len() as f32;
                let mut top = rect.top();
                for (phase, seconds) in bin.iter().enumerate() {
                    let bottom =
                        (top + rect.height() * (seconds / bin_width) as f32).min(rect.bottom());
                    if bottom > top {
                        painter.rect_filled(
                            Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom)),
                            0.,
                            Kind::ALL[phase].timeline_color(),
                        );
                    }
                    top = bottom;
                }
            }
            let x = rect.left() + rect.width() * (self.player.time / duration) as f32;
            cyber::glow_line(
                &painter,
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Color32::WHITE,
            );
            if (response.clicked() || response.dragged())
                && let Some(pos) = response.interact_pointer_pos()
            {
                self.selected_line = None;
                self.player.seek(
                    f64::from((pos.x - rect.left()) / rect.width()) * duration,
                    duration,
                );
            }
        }
        let line = self.cursor_line();
        if let Some(m) = self.simulation.current(self.player.time)
            && (self.layout_only || line == Some(m.line))
        {
            let p = m.position(self.player.time);
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(m.kind.timeline_color(), m.kind.label(self.japanese));
                if self.layout_only {
                    ui.monospace(format!("Path {}: X {:.3} Y {:.3} mm", m.line, p.x, p.y));
                } else {
                    ui.monospace(format!(
                        "{} {}: {}",
                        tr(self.japanese, "Line"),
                        m.line,
                        &self.commands.gcode[m.source.clone()]
                    ));
                    ui.monospace(format!(
                        "{} X {:.3}  Y {:.3}  Z {:.3} mm · F {:.3} mm/min",
                        tr(self.japanese, "Paper"),
                        p.x,
                        p.y,
                        p.z,
                        m.feed
                    ));
                }
            });
        } else if let Some(line) = line {
            ui.monospace(format!(
                "{} {line}: {}",
                tr(self.japanese, "Line"),
                self.command_list.source(&self.commands.gcode, line)
            ));
        }
        if self.player.playing {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui, current_revision: u64) {
        if let Some(path) = &self.path {
            ui.label(path.display().to_string());
        }
        if self.revision != current_revision {
            ui.small(tr(
                self.japanese,
                "Snapshot of earlier commands. Current workspace changes are not shown here.",
            ));
        }
        ui.label(format!(
            "{} · {:.1} {} · {:.1} {} · {} {}",
            if self.layout_only {
                tr(self.japanese, "Layout route (illustrative)")
            } else {
                tr(self.japanese, "Generated plot")
            },
            self.commands.draw_mm,
            tr(self.japanese, "mm draw"),
            self.commands.travel_mm,
            tr(self.japanese, "mm travel"),
            tr(self.japanese, "playback"),
            format_duration(self.simulation.duration)
        ));
        if self.layout_only {
            ui.colored_label(Color32::YELLOW, tr(self.japanese, "Layout only: configured speeds and 3 mm illustrative lifts. Not machine height or run time. No machine G-code."));
        } else {
            ui.small(tr(self.japanese, "Commanded motion + dwell. Initial XY/Z, homing/setup/parking, acceleration and firmware limits are not simulated; no collision check."));
        }
        self.machine.show(
            ui,
            self.cursor_line()
                .filter(|_| self.simulation.unsupported_line.is_none()),
            !self.layout_only && self.simulation.unsupported_line.is_some(),
            self.japanese,
        );
        ui.horizontal_wrapped(|ui| {
            let before = self.isometric;
            ui.selectable_value(&mut self.isometric, false, "2D");
            ui.selectable_value(&mut self.isometric, true, "3D");
            if before != self.isometric {
                self.view = View::default();
            }
            if ui.button(tr(self.japanese, "Reset view")).clicked() {
                self.view = View::default();
            }
            ui.label(format!("{:.0}%", self.view.zoom * 100.));
            ui.weak(tr(
                self.japanese,
                "Ctrl/Cmd+wheel or pinch: zoom · Wheel: scroll · Drag: pan",
            ));
            if self.isometric {
                ui.label(tr(self.japanese, "Z exaggeration"));
                ui.add(
                    egui::DragValue::new(&mut self.z_exaggeration)
                        .range(1.0..=12.0)
                        .speed(0.1)
                        .suffix("×"),
                );
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut self.show_travel,
                tr(self.japanese, "Show pen-up moves"),
            );
            if self.show_travel {
                ui.colored_label(TRAVEL, tr(self.japanese, "Orange: pen up"));
            }
            if !self.layout_only {
                ui.checkbox(
                    &mut self.show_commands,
                    tr(self.japanese, "Show G-code text"),
                );
                if ui.button(tr(self.japanese, "Copy entire file")).clicked() {
                    ui.ctx().copy_text(self.commands.gcode.clone());
                }
            }
            ui.small(format!(
                "{} {} · {} {}",
                self.simulation.down_count,
                tr(self.japanese, "pen-down"),
                self.simulation.up_count,
                tr(self.japanese, "pen-up XY segments")
            ));
        });
        let height = (ui.available_height() - 22.).clamp(220., 900.);
        if self.show_commands && ui.available_width() >= 720. {
            let width = ui.available_width();
            let code_width = (width * 0.4).clamp(330., 520.);
            let canvas_width = width - code_width - ui.spacing().item_spacing.x;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(canvas_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.canvas(ui, height),
                );
                ui.allocate_ui_with_layout(
                    Vec2::new(code_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.commands_panel(ui, height),
                );
            });
        } else if self.show_commands {
            let code_height = (height * 0.4).max(130.);
            self.canvas(
                ui,
                (height - code_height - ui.spacing().item_spacing.y).max(100.),
            );
            self.commands_panel(ui, code_height);
        } else {
            self.canvas(ui, height);
        }
    }

    fn commands_panel(&mut self, ui: &mut egui::Ui, height: f32) {
        let current = self.simulation.current(self.player.time);
        self.command_list.japanese = self.japanese;
        let line = self.cursor_line();
        if let Some(selected) = self.command_list.show(
            ui,
            &self.commands.gcode,
            line.map(|n| n - 1),
            current.map_or(Color32::LIGHT_BLUE, |m| m.kind.color(Color32::LIGHT_BLUE)),
            self.player.playing,
            height,
        ) {
            self.select_line(selected);
            ui.ctx().request_repaint();
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui, height: f32) {
        let (response, painter) = ui.allocate_painter(
            Vec2::new(ui.available_width().max(100.), height),
            Sense::click_and_drag(),
        );
        let rect = response.rect;
        #[cfg(test)]
        {
            self.canvas_rect = rect;
        }
        if let Some(pointer) = response.hover_pos() {
            // egui separates Ctrl/Cmd-wheel and pinch from ordinary page scrolling.
            let factor = ui.input(|i| i.zoom_delta());
            if factor.is_finite() && factor > 0. && factor != 1. {
                self.view.zoom_at(pointer, rect, factor.ln() * 450.);
            }
        }
        if response.dragged_by(egui::PointerButton::Primary)
            || response.dragged_by(egui::PointerButton::Middle)
        {
            self.view.shift += response.drag_delta();
        }
        let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        cyber::stage(&painter, rect);
        let bed = self.simulation.bed;
        let fit = ((rect.width() - 24.).max(1.) / bed.x as f32)
            .min((rect.height() - 24.).max(1.) / bed.y as f32);
        let iso = IsoMap::fit(
            rect.shrink2(Vec2::new(20., 25.)),
            bed.x,
            bed.y,
            self.simulation.max_z,
            self.simulation.min_z,
            self.simulation.paper_z,
            self.z_exaggeration,
        );
        let map = |p: Position| {
            let point = if self.isometric {
                iso.map_or(rect.center(), |m| m.screen(Point::new(p.x, p.y), p.z))
            } else {
                rect.center()
                    + Vec2::new((p.x - bed.x * 0.5) as f32, (bed.y * 0.5 - p.y) as f32) * fit
            };
            self.view.screen(point, rect)
        };
        let paper = Position {
            z: self.simulation.paper_z,
            ..Default::default()
        };
        let corners = [
            paper,
            Position { x: bed.x, ..paper },
            Position {
                x: bed.x,
                y: bed.y,
                ..paper
            },
            Position { y: bed.y, ..paper },
        ];
        painter.add(egui::Shape::convex_polygon(
            corners.map(map).to_vec(),
            Color32::from_rgb(250, 249, 241),
            Stroke::new(1.0f32, cyber::CYAN.gamma_multiply(0.65)),
        ));
        let current = self.simulation.current(self.player.time);
        let show = |kind: Kind| kind != Kind::Travel || self.show_travel;
        let draw = |m: &playback::Motion, to: Position, color: Color32, width: f32| {
            if m.kind == Kind::Dwell
                || (!self.isometric && matches!(m.kind, Kind::Lift | Kind::Lower))
                || !show(m.kind)
            {
                return;
            }
            let a = map(m.from);
            let b = map(to);
            if Rect::from_two_pos(a, b).expand(2.).intersects(rect) {
                painter.line_segment([a, b], Stroke::new(width, color));
            }
        };
        let completed = self
            .simulation
            .moves
            .partition_point(|m| m.end <= self.player.time);
        for path in &self.route_paths {
            if (!self.isometric && matches!(path.kind, Kind::Lift | Kind::Lower))
                || !show(path.kind)
            {
                continue;
            }
            let count = completed
                .saturating_sub(path.first_move)
                .min(path.points.len() - 1);
            let paint = |points: &[Position], color: Color32, width: f32| {
                if points.len() < 2 {
                    return;
                }
                let points: Vec<_> = points.iter().copied().map(map).collect();
                if Rect::from_points(&points).expand(2.).intersects(rect) {
                    painter.add(egui::Shape::line(points, Stroke::new(width, color)));
                }
            };
            paint(&path.points[count..], Color32::from_gray(210), 0.7);
            if count > 0 {
                paint(&path.points[..=count], path.kind.color(path.color), 1.35);
            }
        }
        if let Some(m) = current {
            draw(m, m.position(self.player.time), m.kind.color(m.color), 2.);
        }
        let known_position = self.layout_only
            || self.cursor_line().is_some_and(|line| {
                self.simulation
                    .moves
                    .first()
                    .is_some_and(|m| line >= m.line)
                    && self.machine.pen_target_known(line)
            });
        if known_position && let Some(p) = self.simulation.position(self.player.time) {
            let tip = map(p);
            if self.isometric {
                painter.line_segment(
                    [
                        tip,
                        map(Position {
                            z: self.simulation.paper_z,
                            ..p
                        }),
                    ],
                    Stroke::new(1.0f32, Color32::from_gray(130)),
                );
            }
            cyber::pen_target(&painter, tip, self.player.playing);
        }
        painter.text(
            rect.left_top() + Vec2::new(8., 6.),
            egui::Align2::LEFT_TOP,
            format!(
                "{:.2} × {:.2} mm · {}",
                bed.x,
                bed.y,
                if self.layout_only && self.isometric {
                    tr(self.japanese, "3D layout - illustrative lifts")
                } else if self.isometric {
                    tr(self.japanese, "3D commanded XYZ")
                } else {
                    "+Y ↑"
                }
            ),
            egui::FontId::proportional(11.),
            cyber::MUTED,
        );
    }
}
#[derive(Clone, Copy)]
struct IsoMap {
    anchor: Pos2,
    scale: f32,
    paper_z: f64,
    z_exaggeration: f64,
}

impl IsoMap {
    fn fit(
        rect: Rect,
        bed_x: f64,
        bed_y: f64,
        up: f64,
        down: f64,
        paper_z: f64,
        z_exaggeration: f64,
    ) -> Option<Self> {
        if !(0.001..=10_000.0).contains(&bed_x)
            || !(0.001..=10_000.0).contains(&bed_y)
            || !up.is_finite()
            || !down.is_finite()
            || !paper_z.is_finite()
            || !(1.0..=12.0).contains(&z_exaggeration)
            || up.abs() > 20_000.0
            || down.abs() > 20_000.0
        {
            return None;
        }
        let z_top = up.max(down).max(paper_z) - paper_z;
        let z_bottom = up.min(down).min(paper_z) - paper_z;
        let x_lo = -0.866_025_4 * bed_y;
        let x_hi = 0.866_025_4 * bed_x;
        // Look down onto the front of the paper, retaining the 2D XY handedness.
        let y_lo = -(bed_x + bed_y) * 0.5 - z_top * z_exaggeration;
        let y_hi = -z_bottom * z_exaggeration;
        let scale = (rect.width().max(20.0) / (x_hi - x_lo) as f32)
            .min(rect.height().max(20.0) / (y_hi - y_lo) as f32);
        Some(Self {
            anchor: rect.center()
                - egui::vec2((x_lo + x_hi) as f32 * 0.5, (y_lo + y_hi) as f32 * 0.5) * scale,
            scale,
            paper_z,
            z_exaggeration,
        })
    }

    fn screen(self, point: Point, z: f64) -> Pos2 {
        self.anchor
            + egui::vec2(
                ((point.x - point.y) * 0.866_025_4) as f32,
                (-(point.x + point.y) * 0.5 - (z - self.paper_z) * self.z_exaggeration) as f32,
            ) * self.scale
    }
}

pub(crate) fn format_duration(seconds: f64) -> String {
    let s = seconds.round().max(0.0) as u64;
    if s >= 3600 {
        format!("{} h {:02} min {:02} s", s / 3600, (s % 3600) / 60, s % 60)
    } else if s >= 60 {
        format!("{} min {:02} s", s / 60, s % 60)
    } else {
        format!("{s} s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn inspection() -> ExportInspection {
        let p = Profile::default();
        let path = penplot::Stroke {
            points: vec![
                Point::new(10., 10.),
                Point::new(30., 10.),
                Point::new(30., 30.),
            ],
            closed: false,
            filled: false,
            group: 0,
            layer: "#377DE1".into(),
        };
        let output = Arc::new(penplot::generate(&[path], &p).unwrap());
        ExportInspection::new(None, 7, output, &p)
    }
    fn frame(
        ctx: &egui::Context,
        p: &mut ExportInspection,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900., 700.))),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::TopBottomPanel::bottom("playback_test")
                    .show(ctx, |ui| p.playback_controls(ui));
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| p.show(ui, 7));
                });
            },
        )
    }
    fn click(ctx: &egui::Context, p: &mut ExportInspection, label: &str) {
        let _ = frame(ctx, p, vec![]);
        let output = frame(ctx, p, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == label => {
                    let p = t.pos + t.galley.rect.center().to_vec2();
                    assert!(s.clip_rect.contains(p));
                    Some(p)
                }
                _ => None,
            })
            .unwrap_or_else(|| {
                panic!(
                    "missing {label}, playing={} time={} speed={} duration={} labels={:?}",
                    p.player.playing,
                    p.player.time,
                    p.player.speed,
                    p.simulation.duration,
                    output
                        .shapes
                        .iter()
                        .filter_map(|s| match &s.shape {
                            egui::Shape::Text(t) => Some(t.galley.job.text.clone()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                )
            });
        for pressed in [true, false] {
            let _ = frame(
                ctx,
                p,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
    }
    #[test]
    fn actual_ui_zoom_pan_reset_play_seek_and_3d_preserve_export() {
        let ctx = egui::Context::default();
        let mut p = inspection();
        let original = Arc::clone(&p.commands);
        let gcode = original.gcode.clone();
        let _ = frame(&ctx, &mut p, vec![]);
        let pointer = p.canvas_rect.center() + Vec2::new(30., -20.);
        let _ = frame(&ctx, &mut p, vec![egui::Event::PointerMoved(pointer)]);
        let _ = frame(
            &ctx,
            &mut p,
            vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., 90.),
                modifiers: egui::Modifiers {
                    ctrl: true,
                    command: true,
                    ..egui::Modifiers::NONE
                },
            }],
        );
        assert!(p.view.zoom > 1.);
        assert!((p.view.screen(pointer, p.canvas_rect) - pointer).length() < 0.01);
        assert_eq!(ctx.input(|i| i.smooth_scroll_delta), Vec2::ZERO);
        let zoom = p.view.zoom;
        let _ = frame(
            &ctx,
            &mut p,
            vec![
                egui::Event::PointerMoved(Pos2::new(880., 690.)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -90.),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(p.view.zoom, zoom);
        for events in [
            vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::PointerButton {
                    pos: pointer,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            vec![egui::Event::PointerMoved(pointer + Vec2::new(40., 25.))],
            vec![egui::Event::PointerButton {
                pos: pointer + Vec2::new(40., 25.),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let _ = frame(&ctx, &mut p, events);
        }
        assert!(p.view.shift.length() > 20.);
        click(&ctx, &mut p, "Reset view");
        assert_eq!(p.view.zoom, 1.);
        assert_eq!(p.view.shift, Vec2::ZERO);
        click(&ctx, &mut p, "Play");
        assert!(p.player.playing);
        assert!(p.player.time < p.simulation.duration);
        let _ = frame(&ctx, &mut p, vec![]);
        assert!(p.player.time > 0.);
        click(&ctx, &mut p, "Pause");
        assert!(!p.player.playing);
        let seek = p.timeline_rect.center();
        for pressed in [true, false] {
            let _ = frame(
                &ctx,
                &mut p,
                vec![
                    egui::Event::PointerMoved(seek),
                    egui::Event::PointerButton {
                        pos: seek,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert!((p.player.time - p.simulation.duration * 0.5).abs() < 0.01);
        assert!(!p.player.playing);
        let time = p.player.time;
        click(&ctx, &mut p, "3D");
        assert!(p.isometric);
        assert_eq!(p.player.time, time);
        click(&ctx, &mut p, "End");
        assert_eq!(p.player.time, p.simulation.duration);
        click(&ctx, &mut p, "Start");
        assert_eq!(p.player.time, 0.);
        let output = frame(&ctx, &mut p, vec![]);
        assert!(
            !ctx.tessellate(output.shapes, output.pixels_per_point)
                .is_empty()
        );
        assert!(Arc::ptr_eq(&p.commands, &original));
        assert_eq!(p.commands.gcode, gcode);
        assert_eq!(p.revision, 7);
    }
    #[test]
    fn clicking_source_selects_command_state_and_rewinds_the_playhead() {
        let ctx = egui::Context::default();
        let mut p = inspection();
        let g = p.commands.gcode.clone();
        let down = g
            .lines()
            .position(|line| line.starts_with("G1 Z2.000"))
            .unwrap()
            + 1;
        click(&ctx, &mut p, "Start");
        click(&ctx, &mut p, g.lines().nth(down - 1).unwrap());
        assert_eq!(p.cursor_line(), Some(down));
        assert!(!p.player.playing);
        let labels = |p: &mut ExportInspection| {
            frame(&ctx, p, vec![])
                .shapes
                .into_iter()
                .filter_map(|s| {
                    if let egui::Shape::Text(t) = s.shape {
                        Some(t.galley.job.text.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        assert!(labels(&mut p).contains(&"Down".to_string()));
        click(&ctx, &mut p, "G90");
        assert_eq!(p.player.time, 0.);
        assert!(!labels(&mut p).contains(&"Down".to_string()));
        assert!(labels(&mut p).contains(&"ON".to_string()));
        click(&ctx, &mut p, "Start");
        assert!(!labels(&mut p).contains(&"ON".to_string()));
        click(&ctx, &mut p, "End");
        assert!(labels(&mut p).contains(&"Up".to_string()));
        click(&ctx, &mut p, "Play");
        assert!(p.selected_line.is_none() && p.player.playing);
        assert_eq!(
            p.cursor_line(),
            p.simulation.current(p.player.time).map(|m| m.line)
        );
    }

    fn long_inspection() -> ExportInspection {
        let profile = Profile::default();
        let stroke = penplot::Stroke {
            points: (0..10_001)
                .map(|i| Point::new(10. + (i % 2) as f64, 10. + i as f64 * 0.001))
                .collect(),
            closed: false,
            filled: false,
            group: 0,
            layer: "#377DE1".into(),
        };
        let output = Arc::new(penplot::generate(&[stroke], &profile).unwrap());
        ExportInspection::new(None, 7, output, &profile)
    }

    fn assert_current_visible(p: &ExportInspection) {
        let line = p.cursor_line().unwrap() - 1;
        assert!(
            p.command_list.visible.contains(&line),
            "line {line}, visible {:?}",
            p.command_list.visible
        );
        let highlight = p.command_list.highlight.unwrap();
        assert!(highlight.height() >= 16.);
        assert!(
            p.command_list
                .viewport
                .expand(1.)
                .contains(highlight.center())
        );
    }

    #[test]
    fn live_listing_follows_playback_seek_and_manual_browsing_without_changing_output() {
        let ctx = egui::Context::default();
        let mut p = long_inspection();
        let original = Arc::clone(&p.commands);
        // The generated file is well past the former 12 KB / 48 KB snippet limits.
        assert!(original.gcode.len() > 200_000);
        let _ = frame(&ctx, &mut p, vec![]);
        let _ = frame(&ctx, &mut p, vec![]);
        assert!(p.show_commands && p.command_list.follow);
        assert_current_visible(&p);
        assert!(p.command_list.visible.len() < 40);
        click(&ctx, &mut p, "Play");
        p.player.speed = 100.;
        for _ in 0..40 {
            let _ = frame(&ctx, &mut p, vec![]);
        }
        assert_current_visible(&p);
        let earlier_line = p.simulation.current(p.player.time).unwrap().line;
        let earlier_rows = p.command_list.visible.clone();
        for _ in 0..20 {
            let _ = frame(&ctx, &mut p, vec![]);
        }
        assert!(p.simulation.current(p.player.time).unwrap().line > earlier_line);
        assert!(p.command_list.visible.start > earlier_rows.start);
        assert_current_visible(&p);
        let zoom = p.view.zoom;
        let cursor = p.command_list.viewport.center();
        let _ = frame(
            &ctx,
            &mut p,
            vec![
                egui::Event::PointerMoved(cursor),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., 180.),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert!(!p.command_list.follow);
        assert!(p.player.playing);
        assert_eq!(p.view.zoom, zoom);
        for _ in 0..60 {
            let _ = frame(&ctx, &mut p, vec![]);
        }
        let browsing = p.command_list.visible.clone();
        for _ in 0..10 {
            let _ = frame(&ctx, &mut p, vec![]);
        }
        assert_eq!(p.command_list.visible, browsing);
        click(&ctx, &mut p, "Resume follow");
        assert!(p.command_list.follow);
        assert_current_visible(&p);
        click(&ctx, &mut p, "Pause");
        let paused_time = p.player.time;
        let paused_rows = p.command_list.visible.clone();
        for _ in 0..10 {
            let _ = frame(&ctx, &mut p, vec![]);
        }
        assert_eq!(p.player.time, paused_time);
        assert_eq!(p.command_list.visible, paused_rows);
        click(&ctx, &mut p, "End");
        assert_current_visible(&p);
        click(&ctx, &mut p, "Start");
        assert_current_visible(&p);
        assert!(p.command_list.visible.start < 10);
        click(&ctx, &mut p, "3D");
        assert_current_visible(&p);
        assert!(Arc::ptr_eq(&p.commands, &original));
        assert_eq!(p.commands.gcode, original.gcode);
    }

    #[test]
    fn listing_scrollbar_browsing_and_small_window_keep_controls_visible() {
        let ctx = egui::Context::default();
        let mut p = long_inspection();
        let _ = frame(&ctx, &mut p, vec![]);
        let _ = frame(&ctx, &mut p, vec![]);
        let bar = Pos2::new(
            p.command_list.viewport.right() + 5.,
            p.command_list.viewport.top() + 20.,
        );
        for pressed in [true, false] {
            let _ = frame(
                &ctx,
                &mut p,
                vec![
                    egui::Event::PointerMoved(bar),
                    egui::Event::PointerButton {
                        pos: bar,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert!(!p.command_list.follow);
        click(&ctx, &mut p, "Resume follow");
        for _ in 0..3 {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(650., 560.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::TopBottomPanel::bottom("small_playback")
                        .show(ctx, |ui| p.playback_controls(ui));
                    egui::CentralPanel::default().show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| p.show(ui, 7));
                    });
                },
            );
        }
        assert!(p.command_list.viewport.top() > p.canvas_rect.bottom());
        assert!(p.command_list.viewport.bottom() < p.timeline_rect.top());
        assert_current_visible(&p);
    }

    #[test]
    fn workspace_keeps_playback_on_snapshot_and_editor_has_no_3d() {
        let mut app = crate::Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(20., 20.)], false)
            .unwrap();
        app.rebuild();
        app.request_generation();
        let original = app.export_commands().unwrap();
        app.export_inspection.as_mut().unwrap().player.toggle(10.);
        app.switch_workspace(crate::workspace::Workspace::Edit);
        assert!(!app.export_inspection.as_ref().unwrap().player.playing);
        app.options.x += 1.;
        app.invalidate();
        app.rebuild();
        let old = app.export_inspection.as_ref().unwrap();
        assert!(Arc::ptr_eq(&old.commands, &original));
        assert_ne!(old.revision, app.revision);
        let ctx = egui::Context::default();
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(760., 560.))),
                ..Default::default()
            },
            |ctx| app.update_ui(ctx),
        );
        assert!(!output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text=="3D" || t.galley.job.text=="3D lifts" || t.galley.job.text=="Play")));
        app.request_generation();
        assert!(!Arc::ptr_eq(&app.export_commands().unwrap(), &original));
        assert!(!app.export_inspection.as_ref().unwrap().player.playing);
    }

    #[test]
    fn blocked_profiles_offer_ordered_layout_without_commands_or_export() {
        for preset in [
            penplot::MachinePreset::BambuP1s,
            penplot::MachinePreset::VoxelabAries,
        ] {
            let mut app = crate::Studio {
                profile: Profile::for_machine(preset),
                ..Default::default()
            };
            app.add_mark(
                vec![
                    Point::new(10., 10.),
                    Point::new(20., 10.),
                    Point::new(20., 20.),
                ],
                true,
            )
            .unwrap();
            app.add_mark(vec![Point::new(30., 10.), Point::new(35., 20.)], false)
                .unwrap();
            app.rebuild();
            assert!(!app.planned.is_empty());
            assert!(!app.can_generate());
            assert!(app.generate_commands().is_err());
            let mut p = ExportInspection::from_layout(app.revision, &app.planned, &app.profile);
            assert!(p.layout_only);
            assert!(p.commands.gcode.is_empty());
            assert!(!p.show_commands);
            let drawn: Vec<_> = p
                .simulation
                .moves
                .iter()
                .filter(|m| m.kind == Kind::Draw)
                .collect();
            let first = app.planned[0].points[0];
            assert_eq!((drawn[0].from.x, drawn[0].from.y), (first.x, first.y));
            assert!(p.simulation.moves.iter().any(|m| m.kind == Kind::Travel));
            assert!(p.simulation.moves.iter().any(|m| m.kind == Kind::Lift));
            let ctx = egui::Context::default();
            click(&ctx, &mut p, "Play");
            assert!(p.player.playing);
            click(&ctx, &mut p, "3D");
            let shown = frame(&ctx, &mut p, vec![]);
            assert!(!shown.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text == "Copy entire file" || t.galley.job.text == "Show G-code text")));
            app.export_inspection = Some(p);
            {
                assert!(app.export_commands().is_err());
            }
            // Even a changed profile cannot turn an illustrative snapshot into an export.
            app.profile = Profile::default();
            app.rebuild();
            assert!(app.can_generate());
            assert!(app.export_commands().is_err());
        }
    }

    #[test]
    fn large_routes_keep_every_segment_and_never_join_pen_up_or_color_boundaries() {
        let profile = Profile::default();
        let stroke = |points, layer: &str| penplot::Stroke {
            points,
            layer: layer.into(),
            closed: false,
            filled: false,
            group: 0,
        };
        let paths = vec![
            stroke(
                (0..48_001)
                    .map(|i| Point::new(10. + i as f64 * 0.001, 10. + (i % 3) as f64 * 0.01))
                    .collect(),
                "#000000",
            ),
            stroke(vec![Point::new(65., 15.), Point::new(70., 15.)], "#D16814"),
            stroke(vec![Point::new(70., 15.), Point::new(75., 20.)], "#377DE1"),
        ];
        let output = Arc::new(penplot::generate(&paths, &profile).unwrap());
        let mut p = ExportInspection::new(None, 7, output, &profile);
        assert!(p.simulation.moves.len() > 48_000);
        for path in &p.route_paths {
            for (offset, pair) in path.points.windows(2).enumerate() {
                let m = &p.simulation.moves[path.first_move + offset];
                assert_eq!(pair, [m.from, m.to]);
                assert_eq!(path.kind, m.kind);
                assert_eq!(path.color, m.color);
            }
        }
        assert_eq!(
            p.route_paths
                .iter()
                .map(|p| p.points.len() - 1)
                .sum::<usize>(),
            p.simulation
                .moves
                .iter()
                .filter(|m| m.kind != Kind::Dwell)
                .count()
        );
        assert!(p.route_paths.iter().any(|p| p.points.len() == 48_001));
        let ctx = egui::Context::default();
        for fraction in [0., 0.5, 1.] {
            p.player
                .seek(p.simulation.duration * fraction, p.simulation.duration);
            let output = frame(&ctx, &mut p, vec![]);
            assert!(
                !ctx.tessellate(output.shapes, output.pixels_per_point)
                    .is_empty()
            );
        }
    }

    #[test]
    fn timeline_keeps_phase_durations_and_uses_legible_non_ink_colors() {
        let profile = Profile::default();
        let mut commands = String::from("G1 Z5 F600\nG1 X10 Y10 F600\n");
        for _ in 0..4_000 {
            commands.push_str("; INK #000000\nG1 Z2 F600\nG1 X20 Y10 F600\nG4 P100\nG1 Z5 F600\nG1 X10 Y10 F1200\n");
        }
        let sim = Simulation::from_commands(&commands, &profile);
        assert!(sim.moves.len() > 10_000);
        for resolution in [1, 17, 2000] {
            let bins = timeline_bins(&sim, resolution);
            for (phase, kind) in Kind::ALL.into_iter().enumerate() {
                let expected: f64 = sim
                    .moves
                    .iter()
                    .filter(|m| m.kind == kind)
                    .map(|m| m.end - m.begin)
                    .sum();
                let actual: f64 = bins.iter().map(|b| b[phase]).sum();
                assert!(
                    (expected - actual).abs() < 1e-7,
                    "{kind:?}: {expected} != {actual}"
                );
            }
            let orange =
                Simulation::from_commands(&commands.replace("#000000", "#D16814"), &profile);
            assert_eq!(bins, timeline_bins(&orange, resolution));
        }
        assert_ne!(Kind::Draw.timeline_color(), Color32::BLACK);
        assert_ne!(Kind::Draw.timeline_color(), Kind::Travel.timeline_color());
        assert_eq!(Kind::Draw.timeline_color(), Color32::from_rgb(69, 128, 207));
    }

    #[test]
    fn ordinary_wheel_scrolls_small_preview_and_pinch_zooms_only_over_canvas() {
        let ctx = egui::Context::default();
        let mut p = inspection();
        let run = |p: &mut ExportInspection, events| {
            let mut offset = 0.;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(650., 400.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let scroll = egui::ScrollArea::vertical()
                            .max_height(190.)
                            .show(ui, |ui| p.show(ui, 7));
                        offset = scroll.state.offset.y;
                    });
                },
            );
            offset
        };
        run(&mut p, vec![]);
        run(&mut p, vec![]);
        let pointer = p.canvas_rect.left_top() + Vec2::new(40., 20.);
        let mut offset = run(
            &mut p,
            vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -80.),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        for _ in 0..6 {
            offset = run(&mut p, vec![]);
        }
        assert!(
            offset > 0.,
            "ordinary wheel must reach the parent scroll area"
        );
        assert_eq!(p.view.zoom, 1.);
        // A native pinch event uses the same anchored zoom as Ctrl-wheel.
        let _ = frame(&ctx, &mut p, vec![]);
        let pointer = p.canvas_rect.center();
        let _ = frame(
            &ctx,
            &mut p,
            vec![egui::Event::PointerMoved(pointer), egui::Event::Zoom(1.5)],
        );
        assert!((p.view.zoom - 1.5).abs() < 0.001);
        let _ = frame(
            &ctx,
            &mut p,
            vec![
                egui::Event::PointerMoved(Pos2::new(0., 0.)),
                egui::Event::Zoom(2.),
            ],
        );
        assert!((p.view.zoom - 1.5).abs() < 0.001);
    }

    #[test]
    fn export_completion_preserves_inspection_but_new_generation_resets_it() {
        let mut app = crate::Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(20., 20.)], false)
            .unwrap();
        app.rebuild();
        app.request_generation();
        let output = app.export_commands().unwrap();
        let expected = output.gcode.clone();
        let p = app.export_inspection.as_mut().unwrap();
        p.player.time = p.simulation.duration * 0.4;
        let time = p.player.time;
        p.player.speed = 5.;
        p.player.playing = true;
        p.view.zoom = 3.;
        p.view.shift = Vec2::new(7., 13.);
        p.isometric = true;
        p.z_exaggeration = 9.;
        p.show_travel = true;
        p.show_commands = false;
        p.command_list.follow = false;
        let saved = PathBuf::from("verified-export.GCODE");
        app.open_gcode_snapshot(Some(saved.clone()), output.clone());
        let p = app.export_inspection.as_ref().unwrap();
        assert_eq!(p.path, Some(saved));
        assert_eq!(p.player.time, time);
        assert_eq!(p.player.speed, 5.);
        assert!(p.player.playing);
        assert_eq!(p.view.zoom, 3.);
        assert_eq!(p.view.shift, Vec2::new(7., 13.));
        assert!(p.isometric && p.show_travel);
        assert!(!p.show_commands && !p.command_list.follow);
        assert_eq!(p.z_exaggeration, 9.);
        assert!(Arc::ptr_eq(&p.commands, &output));
        assert_eq!(app.export_commands().unwrap().gcode, expected);
        app.request_generation();
        let p = app.export_inspection.as_ref().unwrap();
        assert_eq!(p.path, None);
        assert_eq!(p.view.zoom, 1.);
        assert!(!p.player.playing && !p.isometric);
        assert!(p.command_list.follow);
        assert_eq!(p.player.time, p.simulation.duration);
    }

    #[test]
    fn gui_playback_at_two_fps_keeps_real_time() {
        let ctx = egui::Context::default();
        let mut p = inspection();
        p.player.seek(0., p.simulation.duration);
        p.player.toggle(p.simulation.duration);
        let run = |p: &mut ExportInspection, time| {
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| p.playback_controls(ui));
                },
            );
        };
        run(&mut p, 0.);
        let baseline = p.player.time;
        for i in 1..=5 {
            run(&mut p, i as f64 * 0.5);
        }
        assert!((p.player.time - baseline - 2.5).abs() < 1e-6);
        p.pause();
        run(&mut p, 500.);
        assert!((p.player.time - baseline - 2.5).abs() < 1e-6);
    }

    #[test]
    fn japanese_preview_controls_follow_language_without_resetting_playback() {
        let ctx = egui::Context::default();
        let mut p = inspection();
        p.japanese = true;
        click(&ctx, &mut p, "再生");
        assert!(p.player.playing);
        click(&ctx, &mut p, "一時停止");
        assert!(!p.player.playing);
        let output = frame(&ctx, &mut p, vec![]);
        let labels: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.job.text.as_str()),
                _ => None,
            })
            .collect();
        assert!(labels.contains(&"表示をリセット"));
        assert!(labels.contains(&"再生に追従"));
        assert!(labels.contains(&"描画"));
        assert!(!labels.contains(&"Reset view"));
        let time = p.player.time;
        p.japanese = false;
        let _ = frame(&ctx, &mut p, vec![]);
        assert_eq!(p.player.time, time);
        click(&ctx, &mut p, "Reset view");
    }

    #[test]
    fn unsupported_commands_show_a_diagnostic_instead_of_partial_playback() {
        let mut output = penplot::generate(
            &[penplot::Stroke {
                points: vec![Point::new(10., 10.), Point::new(20., 20.)],
                closed: false,
                filled: false,
                group: 0,
                layer: String::new(),
            }],
            &Profile::default(),
        )
        .unwrap();
        output.gcode.push_str("G91\n");
        let mut p = ExportInspection::new(None, 7, Arc::new(output), &Profile::default());
        let ctx = egui::Context::default();
        let shown = frame(&ctx, &mut p, vec![]);
        assert!(shown.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.job.text.starts_with("Unsupported G-code:"))));
        assert!(p.simulation.moves.is_empty());
        assert_eq!(p.player.time, 0.);
        assert!(p.route_paths.is_empty());
    }

    #[test]
    fn zoom_bounds_and_isometric_axes_are_stable() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.));
        let mut v = View::default();
        let pointer = Pos2::new(203., 180.);
        v.zoom_at(pointer, rect, 1e6);
        assert_eq!(v.zoom, 32.);
        assert!((v.screen(pointer, rect) - pointer).length() < 0.01);
        v.zoom_at(pointer, rect, -1e6);
        assert_eq!(v.zoom, 0.25);
        assert!((v.screen(pointer, rect) - pointer).length() < 0.01);
        let map = IsoMap::fit(rect, 100., 100., 5., 2., 2., 3.).unwrap();
        let origin = Point::new(0., 0.);
        assert!(map.screen(Point::new(10., 0.), 0.).x > map.screen(origin, 0.).x);
        assert!(map.screen(Point::new(0., 10.), 0.).x < map.screen(origin, 0.).x);
        assert!(map.screen(origin, 5.).y < map.screen(origin, 2.).y);
        let o = map.screen(origin, 2.);
        let x = map.screen(Point::new(10., 0.), 2.) - o;
        let y = map.screen(Point::new(0., 10.), 2.) - o;
        assert!(
            x.x * y.y - x.y * y.x < 0.,
            "3D must preserve the front-facing XY orientation"
        );
        let elevated = IsoMap::fit(rect, 100., 100., 75., 72., 72., 3.).unwrap();
        for z in [2., 3.5, 5.] {
            for point in [
                origin,
                Point::new(100., 0.),
                Point::new(100., 100.),
                Point::new(0., 100.),
            ] {
                let a = map.screen(point, z);
                assert!((a - elevated.screen(point, z + 70.)).length() < 0.001);
                assert!(rect.expand(0.01).contains(a));
            }
        }
        assert_eq!(format_duration(59.5), "1 min 00 s");
    }
}
