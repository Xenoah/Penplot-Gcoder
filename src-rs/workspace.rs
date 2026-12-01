//! Workspaces change presentation only; document, camera and import transactions live in Studio.
use super::export_preview::tr;
use super::*;

#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
pub(super) enum Workspace {
    #[default]
    Edit,
    Import,
    Preview,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum InspectorTab {
    #[default]
    Layers,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkflowAction {
    Import,
    Edit,
    FinishImport,
    Generate,
    Layout,
    Review,
    Export,
    Wait(&'static str),
    Blocked,
}

impl Workspace {
    fn label(self) -> &'static str {
        match self {
            Self::Edit => "Edit",
            Self::Import => "Import",
            Self::Preview => "G-code Preview",
        }
    }
}

fn dock_widths(width: f32) -> (f32, f32) {
    (
        (width * 0.19).clamp(150.0, 240.0),
        (width * 0.22).clamp(180.0, 280.0),
    )
}

impl Studio {
    pub(super) fn switch_workspace(&mut self, workspace: Workspace) {
        if self.workspace != workspace {
            if let Some(inspection) = &mut self.export_inspection {
                inspection.pause();
            }
            self.workspace = workspace;
            // A pointer gesture cannot continue in a different work surface.
            // Neither committed geometry nor its history/camera is changed.
            self.placement_drag = None;
            self.object_context = None;
        }
        self.show_gcode = workspace == Workspace::Preview;
    }

    fn workflow_action(&self) -> WorkflowAction {
        if self.text_dialog.is_some() {
            WorkflowAction::Wait("Finish text editing")
        } else if self.import_dialog.is_some() || self.import_task.is_some() {
            WorkflowAction::Wait("Importing…")
        } else if self.raster_import.is_busy() {
            if self.workspace == Workspace::Import {
                WorkflowAction::Wait("Finish image import")
            } else {
                WorkflowAction::FinishImport
            }
        } else if self.placement_drag.is_some() {
            WorkflowAction::Wait("Finish placement")
        } else if self.pending_generation.is_some() {
            WorkflowAction::Wait("Generating…")
        } else if self.layers.is_empty() {
            WorkflowAction::Import
        } else if self.workspace == Workspace::Import {
            WorkflowAction::Edit
        } else if self.can_export() {
            if self.workspace == Workspace::Preview {
                WorkflowAction::Export
            } else {
                WorkflowAction::Review
            }
        } else if self.can_inspect_layout() {
            if self
                .export_inspection
                .as_ref()
                .is_some_and(|i| i.layout_only && i.revision == self.revision)
            {
                WorkflowAction::Review
            } else {
                WorkflowAction::Layout
            }
        } else if self.can_request_generation()
            && (self.error.is_none() || self.preview_dirty || self.plan_task.is_some())
        {
            WorkflowAction::Generate
        } else {
            WorkflowAction::Blocked
        }
    }

    pub(super) fn workflow_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            for workspace in [Workspace::Import, Workspace::Edit, Workspace::Preview] {
                if cyber::tab(ui, self.workspace == workspace, workspace.label()).clicked() {
                    self.switch_workspace(workspace);
                }
            }
            ui.separator();
            let action = self.workflow_action();
            let label = match action {
                WorkflowAction::Import => "Add artwork…",
                WorkflowAction::Edit => "Continue to Edit",
                WorkflowAction::FinishImport => "Finish image import",
                WorkflowAction::Generate if self.export_inspection.is_some() => {
                    tr(self.japanese, "Regenerate G-code")
                }
                WorkflowAction::Generate => tr(self.japanese, "Generate G-code"),
                WorkflowAction::Layout => tr(self.japanese, "Preview layout route"),
                WorkflowAction::Review if self.profile.export_blocker().is_some() => {
                    tr(self.japanese, "Review layout route")
                }
                WorkflowAction::Review => tr(self.japanese, "Review G-code"),
                WorkflowAction::Export => tr(self.japanese, "Export G-code…"),
                WorkflowAction::Wait(label) => label,
                WorkflowAction::Blocked => tr(self.japanese, "Generate G-code"),
            };
            let enabled = !matches!(action, WorkflowAction::Wait(_) | WorkflowAction::Blocked);
            let response = ui.add_enabled(
                enabled,
                egui::Button::new(RichText::new(label).strong().color(cyber::BACKGROUND))
                    .fill(ACCENT)
                    .min_size(Vec2::new(148., 30.)),
            );
            if response.clicked() {
                match action {
                    WorkflowAction::Import => self.select_files(ctx),
                    WorkflowAction::Edit => self.switch_workspace(Workspace::Edit),
                    WorkflowAction::FinishImport => self.switch_workspace(Workspace::Import),
                    WorkflowAction::Generate => self.request_generation(),
                    WorkflowAction::Layout => self.inspect_layout(),
                    WorkflowAction::Review => self.switch_workspace(Workspace::Preview),
                    WorkflowAction::Export => self.save_gcode(),
                    _ => {}
                }
            }
            if action == WorkflowAction::Export {
                ui.menu_button("More exports", |ui| {
                    if ui.button("Export colors…").clicked() {
                        ui.close();
                        self.save_colors();
                    }
                });
            }
            if self.pending_generation.is_some() {
                ui.spinner();
            }
        });
        if self.workflow_action() == WorkflowAction::Blocked {
            ui.colored_label(WARN, self.generation_unavailable_reason());
        } else if self
            .export_inspection
            .as_ref()
            .is_some_and(|i| i.layout_only)
        {
            ui.colored_label(
                WARN,
                tr(
                    self.japanese,
                    "Layout preview only. Machine G-code export is still blocked.",
                ),
            );
        } else if self.export_inspection.is_some() && !self.can_export() {
            ui.colored_label(
                WARN,
                tr(self.japanese, "Changed — regenerate before export"),
            );
        }
    }

    pub(super) fn finish_import_navigation(&mut self) {
        if self.workspace == Workspace::Import
            && self.import_task.is_none()
            && !self.raster_import.is_busy()
            && self.notices.is_empty()
        {
            self.inspector_tab = InspectorTab::Layers;
            self.switch_workspace(Workspace::Edit);
        }
    }

    pub(super) fn workspace_ui(&mut self, ctx: &egui::Context) {
        let (left, right) = dock_widths(ctx.screen_rect().width());
        if self.workspace != Workspace::Preview {
            egui::SidePanel::left("tool_dock").exact_width(left).resizable(false).show(ctx, |ui| {
            egui::ScrollArea::vertical().id_salt(("tools", self.workspace)).show(ui, |ui| {
                match self.workspace {
                    Workspace::Edit => {
                        section(ui, "TOOLBOX");
                        ui.add_enabled_ui(!self.raster_import.is_busy() && self.text_dialog.is_none(), |ui| {
                            for tool in [Tool::Pan, Tool::Transform, Tool::Rotate, Tool::Bucket, Tool::Line, Tool::Rectangle, Tool::Ellipse, Tool::Freehand] {
                                if ui.add_sized([ui.available_width(), 28.0],
                                    egui::Button::selectable(self.tools == tool, tool.label_localized(self.japanese))).clicked() {
                                    self.tools = tool;
                                    if tool == Tool::Bucket {self.grayscale_preview=true;}
                                    self.draft.clear();
                                    self.placement_drag = None;
                                }
                            }
                            if ui.add_sized([ui.available_width(), 28.0], egui::Button::new("Text…")).clicked() {
                                self.open_text_dialog(None);
                            }
                            ui.separator();
                            section(ui, "TOOL OPTIONS");
                            ui.small(match self.tools {
                                Tool::Bucket => "Click a closed region to fill it with a monochrome pen pattern.",
                                Tool::Transform => "Select a layer. Drag inside to move it, or drag a corner to scale it.",
                                Tool::Rotate => "Drag the selected layer’s round handle. Shift snaps to 15°.",
                                Tool::Pan => "Drag to pan. Scroll to zoom. Click a path to select.",
                                _ => "Drag on the bed to draw. Escape cancels the current stroke.",
                            });
                            if self.tools == Tool::Bucket {self.bucket_panel(ui);} else {self.placement_panel(ui);}
                        });
                    }
                    Workspace::Import => {
                        section(ui, "SOURCES");
                        if ui.add_enabled(!self.raster_import.is_busy() && self.import_task.is_none() && self.import_dialog.is_none(), egui::Button::new("Choose artwork…")).clicked() {
                            self.select_files(&ui.ctx().clone());
                        }
                        ui.small("SVG / DXF / PNG / JPEG");
                        self.import_panel(ui);
                        ui.separator();
                        for notice in &self.notices { ui.colored_label(WARN, notice); }
                    }
                    Workspace::Preview => {}
                }
            });
        });
        }
        egui::SidePanel::right("layer_dock")
            .exact_width(right)
            .resizable(false)
            .show(ctx, |ui| {
                self.active_profile_summary(ui);
                ui.separator();
                if self.workspace == Workspace::Edit {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(
                            &mut self.inspector_tab,
                            InspectorTab::Layers,
                            "Layers",
                        );
                        ui.selectable_value(
                            &mut self.inspector_tab,
                            InspectorTab::Settings,
                            "Slice settings",
                        );
                    });
                    ui.separator();
                }
                let settings = self.workspace == Workspace::Edit
                    && self.inspector_tab == InspectorTab::Settings;
                egui::ScrollArea::vertical()
                    .id_salt(("inspector_scroll", settings))
                    .show(ui, |ui| {
                        if settings {
                            section(ui, "SLICE SETTINGS");
                            egui::CollapsingHeader::new("Paths & fill")
                                .default_open(true)
                                .show(ui, |ui| self.route_panel(ui));
                            egui::CollapsingHeader::new("Image path filter")
                                .show(ui, |ui| self.min_stroke_controls(ui));
                            let open = self.open_machine_settings.then_some(true);
                            self.open_machine_settings = false;
                            let machine = egui::CollapsingHeader::new("Printer & preset settings")
                                .open(open)
                                .show(ui, |ui| self.machine_panel(ui));
                            if open.is_some() {
                                machine.header_response.scroll_to_me(Some(egui::Align::TOP));
                            }
                        } else {
                            ui.small("Visible layers are included in the output.");
                            self.artwork_panel(ui);
                        }
                    });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            #[cfg(test)]
            {
                self.canvas_rect = ui.available_rect_before_wrap();
            }
            match self.workspace {
                Workspace::Import if self.raster_import.is_busy() => {
                    if self.import_task.is_some() {
                        ui.spinner();
                        ui.label("Reading vector files… image settings will follow.");
                    } else if let Some((item, settings)) =
                        self.raster_import.show(ui, &self.import_options)
                    {
                        self.add_raster_layer(item, settings);
                    }
                }
                Workspace::Preview => self.preview_workspace(ui),
                _ => {
                    if self.workspace == Workspace::Edit
                        && self.layers.is_empty()
                        && !self.raster_import.is_busy()
                    {
                        ui.label(
                            RichText::new(if self.japanese {
                                "線から、動きへ。"
                            } else {
                                "TURN LINES INTO MOTION."
                            })
                            .size(25.)
                            .strong()
                            .color(cyber::TEXT),
                        );
                        ui.label(
                            RichText::new("01 IMPORT   /   02 EDIT   /   03 G-CODE")
                                .monospace()
                                .size(11.)
                                .color(cyber::CYAN),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Add artwork…").clicked() {
                                self.select_files(ctx);
                            }
                            if ui.button("Add text…").clicked() {
                                self.open_text_dialog(None);
                            }
                            ui.small("Or choose a drawing tool on the left.");
                        });
                    }
                    ui.add_enabled_ui(!self.raster_import.is_busy(), |ui| self.canvas(ui));
                }
            }
        });
    }

    fn active_profile_summary(&mut self, ui: &mut egui::Ui) {
        cyber::section(
            ui,
            if self.japanese {
                "MACHINE / 機械"
            } else {
                "MACHINE / PROFILE"
            },
        );
        // Derive both labels from the current saved profile, never from a stale
        // combo-box selection or a filename. Unknown/custom hardware stays explicit.
        let printer = match self.profile.machine_preset {
            Some(preset) => preset.name(),
            None if self.profile.k9_start_gcode.is_some() => "EasyThreed K9",
            None => "Custom Cartesian",
        };
        for (label, value) in [
            (
                if self.japanese {
                    "プリンター"
                } else {
                    "Printer"
                },
                printer,
            ),
            (
                if self.japanese {
                    "プリセット"
                } else {
                    "Preset"
                },
                self.profile.name.as_str(),
            ),
        ] {
            ui.small(label);
            ui.add(egui::Label::new(RichText::new(value).strong()).truncate())
                .on_hover_text(value);
        }
        if ui.small_button("Printer / preset settings…").clicked() {
            self.switch_workspace(Workspace::Edit);
            self.inspector_tab = InspectorTab::Settings;
            self.open_machine_settings = true;
        }
    }

    fn preview_workspace(&mut self, ui: &mut egui::Ui) {
        if let Some(reason) = self.profile.export_blocker() {
            ui.heading(tr(self.japanese, "G-code Preview"));
            ui.colored_label(super::WARN, reason);
            if self.can_inspect_layout()
                && ui
                    .button(tr(self.japanese, "Preview layout route"))
                    .clicked()
            {
                self.inspect_layout();
            }
            if !self
                .export_inspection
                .as_ref()
                .is_some_and(|i| i.layout_only)
            {
                ui.label(tr(self.japanese, "Preview the ordered layout route when planning finishes. Machine commands remain unavailable."));
                return;
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading(tr(self.japanese, "G-code Preview"));
            if ui.button(tr(self.japanese, "Back to Edit")).clicked() {
                self.switch_workspace(Workspace::Edit);
            }
        });
        if let Some(inspection) = &mut self.export_inspection {
            inspection.japanese = self.japanese;
            egui::ScrollArea::vertical()
                .id_salt("gcode_workspace")
                .show(ui, |ui| {
                    ui.strong(inspection.title());
                    inspection.show(ui, self.revision);
                });
        } else {
            ui.label(tr(
                self.japanese,
                "Import or draw artwork, then click Generate G-code.",
            ));
            ui.small(tr(self.japanese, "Review the generated commands here, then use Export G-code. Edits require a new generation."));
        }
    }

    pub(super) fn generation_unavailable_reason(&self) -> String {
        if self.text_dialog.is_some() || self.raster_import.is_busy() {
            "Apply or cancel the pending text/image import before exporting.".into()
        } else if self.import_dialog.is_some() || self.import_task.is_some() {
            "Wait for the import to finish before exporting.".into()
        } else if self.placement_drag.is_some() {
            "Finish or cancel the current placement gesture before exporting.".into()
        } else if let Some(reason) = self.profile.export_blocker() {
            reason.into()
        } else if let Some(error) = &self.error {
            format!("Cannot export: {error}")
        } else if !self.layers.iter().any(|layer| layer.visible) {
            "No visible artwork to export. Add or show a layer.".into()
        } else if self.preview_dirty || self.plan_task.is_some() {
            "Preparing the current route…".into()
        } else {
            "No drawable paths remain. Check Minimum image stroke and the visible layers.".into()
        }
    }

    pub(super) fn can_request_generation(&self) -> bool {
        self.layers.iter().any(|l| l.visible)
            && self.text_dialog.is_none()
            && !self.raster_import.is_busy()
            && self.import_dialog.is_none()
            && self.import_task.is_none()
            && self.placement_drag.is_none()
            && self.profile.export_blocker().is_none()
    }

    fn can_inspect_layout(&self) -> bool {
        self.profile.export_blocker().is_some()
            && !self.planned.is_empty()
            && !self.preview_dirty
            && self.plan_task.is_none()
            && self.text_dialog.is_none()
            && !self.raster_import.is_busy()
            && self.import_dialog.is_none()
            && self.import_task.is_none()
            && self.placement_drag.is_none()
    }

    fn inspect_layout(&mut self) {
        if self.can_inspect_layout() {
            self.export_inspection = Some(ExportInspection::from_layout(
                self.revision,
                &self.planned,
                &self.profile,
            ));
            self.switch_workspace(Workspace::Preview);
        }
    }

    pub(super) fn can_export(&self) -> bool {
        self.can_generate()
            && self
                .export_inspection
                .as_ref()
                .is_some_and(|i| !i.layout_only && i.revision == self.revision)
    }

    pub(super) fn export_unavailable_reason(&self) -> String {
        if !self.can_generate() {
            return self.generation_unavailable_reason();
        }
        match &self.export_inspection {
            None => "Click Generate G-code, review its Preview, then Export.".into(),
            Some(i) if i.revision != self.revision => {
                "The job changed. Generate G-code again before Export.".into()
            }
            _ => "Generated G-code is ready to export.".into(),
        }
    }

    pub(super) fn export_commands(&self) -> Result<Arc<Output>, String> {
        if !self.can_export() {
            return Err(self.export_unavailable_reason());
        }
        Ok(self.export_inspection.as_ref().unwrap().commands.clone())
    }

    pub(super) fn request_generation(&mut self) {
        if self.can_request_generation() && (self.preview_dirty || self.plan_task.is_some()) {
            self.pending_generation = Some(self.revision);
            self.status = "Generating the current job…".into();
        } else {
            self.pending_generation = None;
            self.inspect_gcode();
        }
    }

    pub(super) fn finish_pending_generation(&mut self) {
        if self.pending_generation.is_some() && !self.preview_dirty && self.plan_task.is_none() {
            let revision = self.pending_generation.take().unwrap();
            if revision == self.revision {
                self.inspect_gcode();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_reloaded_projects_generate_drawing_commands_without_a_mode_switch() {
        for preset in [None, Some(MachinePreset::VoxelabAries)] {
            let mut app = Studio::default();
            app.apply_machine_preset(preset);
            if preset.is_some() {
                app.profile.pen_down_z = 12.;
                app.profile.pen_up_z = 16.;
            }
            app.add_mark(vec![Point::new(90., 90.), Point::new(100., 90.)], false)
                .unwrap();
            app.rebuild();
            app.request_generation();
            let commands = app.export_commands().unwrap();
            assert!(commands.gcode.contains(if preset.is_some() {
                "G1 Z12.000"
            } else {
                "G1 Z2.000"
            }));
            assert!(
                export_preview::Simulation::from_commands(&commands.gcode, &app.profile).down_count
                    > 0
            );
            let project = Project::from_json(&app.as_project().to_json().unwrap()).unwrap();
            let profile = project.profile.clone();
            app.apply_project(PathBuf::from("saved.penplot"), project);
            app.rebuild();
            assert!(!app.can_export());
            app.request_generation();
            assert_eq!(app.profile, profile);
            assert_eq!(app.export_commands().unwrap().gcode, commands.gcode);
            let ctx = egui::Context::default();
            let frame = ctx.run(egui::RawInput::default(), |ctx| app.update_ui(ctx));
            assert!(!frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text.to_lowercase().contains("air run"))));
        }
    }

    #[test]
    fn aries_edit_generate_preview_export_refreshes_the_selected_job_mode() {
        let mut app = Studio::default();
        app.apply_machine_preset(Some(MachinePreset::VoxelabAries));
        app.add_mark(vec![Point::new(90., 100.), Point::new(110., 100.)], false)
            .unwrap();
        app.rebuild();
        assert_eq!(app.workflow_action(), WorkflowAction::Layout);
        app.profile.pen_down_z = 12.;
        app.profile.pen_up_z = 16.;
        app.invalidate();
        app.rebuild();
        app.request_generation();
        assert_eq!(app.workspace, Workspace::Preview);
        assert_eq!(app.workflow_action(), WorkflowAction::Export);
        let first = app.export_commands().unwrap();
        assert!(first.gcode.contains("M603 MINX"));
        assert!(!first.gcode.lines().any(|s| s == "G28"));
        app.switch_workspace(Workspace::Edit);
        app.profile.aries_job.as_mut().unwrap().home_before_run = true;
        app.invalidate();
        app.rebuild();
        assert!(!app.can_export());
        app.request_generation();
        let second = app.export_commands().unwrap();
        assert!(!Arc::ptr_eq(&first, &second));
        assert!(second.gcode.contains("G28\nM132 X Y Z A B"));
        assert!(app.profile.plot_command_range(&second.gcode).is_ok());
    }

    #[test]
    fn layout_action_requires_current_plan_and_preserves_export_blocker() {
        for preset in [MachinePreset::BambuP1s, MachinePreset::VoxelabAries] {
            let mut app = Studio {
                profile: Profile::for_machine(preset),
                ..Default::default()
            };
            app.add_mark(vec![Point::new(10., 10.), Point::new(20., 20.)], false)
                .unwrap();
            assert!(!app.can_inspect_layout());
            app.rebuild();
            assert_eq!(app.workflow_action(), WorkflowAction::Layout);
            app.inspect_layout();
            assert_eq!(app.workspace, Workspace::Preview);
            assert_eq!(app.workflow_action(), WorkflowAction::Review);
            assert!(app.profile.export_blocker().is_some());
            assert!(app.export_commands().is_err());
            app.options.x += 1.;
            app.invalidate();
            assert!(!app.can_inspect_layout());
            app.rebuild();
            assert_eq!(app.workflow_action(), WorkflowAction::Layout);
            app.inspect_layout();
            assert_eq!(
                app.export_inspection.as_ref().unwrap().revision,
                app.revision
            );
        }
    }

    #[test]
    fn primary_action_tracks_snapshot_mode_and_pending_imports() {
        let mut app = Studio::default();
        assert_eq!(app.workflow_action(), WorkflowAction::Import);
        app.add_mark(vec![Point::new(10., 10.), Point::new(20., 20.)], false)
            .unwrap();
        app.rebuild();
        assert_eq!(app.workflow_action(), WorkflowAction::Generate);
        app.request_generation();
        assert_eq!(app.workflow_action(), WorkflowAction::Export);
        let commands = app.export_commands().unwrap();
        app.switch_workspace(Workspace::Edit);
        assert_eq!(app.workflow_action(), WorkflowAction::Review);
        assert!(Arc::ptr_eq(&commands, &app.export_commands().unwrap()));
        assert_eq!(app.workflow_action(), WorkflowAction::Review);
        assert!(app.can_export());
        app.options.x += 1.;
        app.invalidate();
        assert_eq!(app.workflow_action(), WorkflowAction::Generate);
        app.request_generation();
        assert_eq!(app.workflow_action(), WorkflowAction::Wait("Generating…"));
        app.rebuild();
        app.finish_pending_generation();
        assert_eq!(app.workflow_action(), WorkflowAction::Export);
        app.raster_import.extend(vec![PathBuf::from("pending.png")]);
        assert_eq!(app.workflow_action(), WorkflowAction::FinishImport);
        assert!(!app.can_export());
        app.switch_workspace(Workspace::Import);
        assert_eq!(
            app.workflow_action(),
            WorkflowAction::Wait("Finish image import")
        );
    }

    #[test]
    fn completed_import_moves_to_edit_but_keeps_pending_images_and_notices_visible() {
        for (pending_image, warning, workspace, expected) in [
            (false, false, Workspace::Import, Workspace::Edit),
            (true, false, Workspace::Import, Workspace::Import),
            (false, true, Workspace::Import, Workspace::Import),
            (false, false, Workspace::Preview, Workspace::Preview),
        ] {
            let mut app = Studio::default();
            app.switch_workspace(workspace);
            if pending_image {
                app.raster_import.extend(vec![PathBuf::from("next.png")]);
            }
            let artwork = penplot::import_bytes(
                "sample.svg",
                include_bytes!("../examples/alignment-card.svg"),
                &ImportOptions::default(),
            )
            .unwrap();
            let (sender, receiver) = mpsc::channel();
            app.import_task = Some(receiver);
            sender
                .send(ImportReport {
                    items: vec![Imported {
                        name: "sample.svg".into(),
                        artwork,
                    }],
                    notices: if warning {
                        vec!["Review import warning".into()]
                    } else {
                        vec![]
                    },
                })
                .unwrap();
            app.poll_import();
            assert_eq!(app.workspace, expected);
            assert_eq!(app.layers.len(), 1);
            assert_eq!(app.selected, Some(Selection::Layer(0)));
        }
    }

    #[test]
    fn actual_primary_button_generates_then_review_preserves_commands() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(20., 20.)], false)
            .unwrap();
        app.rebuild();
        let ctx = egui::Context::default();
        cyber::install(&ctx);
        let frame = |app: &mut Studio, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(760., 560.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::TopBottomPanel::top("test_header").show(ctx, |ui| app.header(ui, ctx));
                },
            )
        };
        let click = |app: &mut Studio, label: &str| {
            let _ = frame(app, vec![]);
            let output = frame(app, vec![]);
            let pos = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        let point = t.pos + t.galley.rect.center().to_vec2();
                        assert!(s.clip_rect.contains(point));
                        Some(point)
                    }
                    _ => None,
                })
                .expect("primary action is visible on a narrow window");
            for pressed in [true, false] {
                let _ = frame(
                    app,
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
        };
        click(&mut app, "Generate G-code");
        assert_eq!(app.workspace, Workspace::Preview);
        let original = app.export_commands().unwrap();
        let revision = app.revision;
        assert!(cyber::motion_enabled(&ctx));
        click(&mut app, "Motion FX");
        assert!(!cyber::motion_enabled(&ctx));
        assert_eq!(app.revision, revision);
        assert!(Arc::ptr_eq(&original, &app.export_commands().unwrap()));
        app.switch_workspace(Workspace::Edit);
        click(&mut app, "Review G-code");
        assert_eq!(app.workspace, Workspace::Preview);
        assert!(Arc::ptr_eq(&original, &app.export_commands().unwrap()));
        app.options.x += 2.;
        app.invalidate();
        app.rebuild();
        click(&mut app, "Regenerate G-code");
        assert_ne!(original.gcode, app.export_commands().unwrap().gcode);
        app.options.x = -1000.;
        app.invalidate();
        app.rebuild();
        assert_eq!(app.workflow_action(), WorkflowAction::Blocked);
        assert!(!app.can_export());
    }

    #[test]
    fn generate_then_preview_then_export_reuses_exact_commands_and_edits_require_regeneration() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(30., 20.)], false)
            .unwrap();
        app.rebuild();
        assert!(app.can_generate());
        assert!(!app.can_export());
        app.switch_workspace(Workspace::Preview);
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| app.preview_workspace(ui));
        });
        assert!(app.export_inspection.is_none()); // Visiting Preview cannot generate.
        app.request_generation();
        assert_eq!(app.workspace, Workspace::Preview);
        let saved = app.export_commands().unwrap();
        assert!(Arc::ptr_eq(
            &saved,
            &app.export_inspection.as_ref().unwrap().commands
        ));
        assert!(app.can_export());
        app.options.x += 3.;
        app.invalidate();
        app.rebuild();
        assert!(app.export_commands().is_err());
        app.request_generation();
        assert_ne!(saved.gcode, app.export_commands().unwrap().gcode);
        app.request_generation();
        assert!(app.can_export());
        let plot = app.export_commands().unwrap();
        assert_eq!(plot.gcode, app.generate_commands().unwrap().gcode);
    }

    #[test]
    fn connected_text_generate_preview_export_and_toggle_do_not_mutate_saved_shapes() {
        let project =
            Project::from_json(include_bytes!("../examples/engraving-text.penplot")).unwrap();
        let mut app = Studio::default();
        app.apply_project(PathBuf::from("font-not-installed.penplot"), project);
        let source = app.layers[0].strokes.clone();
        app.options.continuous_text = false;
        app.rebuild();
        app.request_generation();
        let before = app.export_commands().unwrap();
        app.options.continuous_text = true;
        app.invalidate();
        assert!(app.export_commands().is_err());
        app.rebuild();
        assert!(app.planned.len() < source.len() / 2);
        assert!(
            app.route_targets
                .iter()
                .all(|target| *target == Some(object_edit::Selection::Layer(0)))
        );
        app.request_generation();
        let after = app.export_commands().unwrap();
        assert!(after.seconds < before.seconds);
        assert_eq!(source, app.layers[0].strokes);
        let saved = app.as_project().to_json().unwrap();
        let mut restored = Studio::default();
        restored.apply_project(
            PathBuf::from("restored.penplot"),
            Project::from_json(&saved).unwrap(),
        );
        restored.rebuild();
        restored.request_generation();
        assert_eq!(restored.export_commands().unwrap().gcode, after.gcode);
    }

    #[test]
    fn edits_cancel_queued_generation_and_old_snapshots_stay_unexportable() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(30., 20.)], false)
            .unwrap();
        app.request_generation();
        assert!(app.pending_generation.is_some());
        app.options.x += 2.;
        app.invalidate();
        assert!(app.pending_generation.is_none());
        app.rebuild();
        app.finish_pending_generation();
        assert!(app.export_inspection.is_none());
        assert!(!app.can_export());
    }

    #[test]
    fn changing_machine_presets_cancels_pending_generation_without_losing_artwork() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(30., 20.)], false)
            .unwrap();
        app.rebuild();
        assert!(app.can_generate());
        app.inspect_gcode();

        app.pending_generation = Some(app.revision);
        app.apply_machine_preset(Some(MachinePreset::BambuP1s));
        app.rebuild();
        assert!(app.pending_generation.is_none());
        assert!(!app.can_generate());
        assert!(app.generate_commands().unwrap_err().contains("layout-only"));
        assert!(app.generate_commands().unwrap_err().contains("layout-only"));
        assert_eq!(app.planned.len(), 1);
        assert_eq!(app.layers.len(), 1);

        app.apply_machine_preset(Some(MachinePreset::VoxelabAries));
        app.rebuild();
        assert!(!app.can_generate());
        assert!(
            app.generation_unavailable_reason()
                .contains("measured Draw Z")
        );
        app.profile.pen_up_z = 6.;
        app.profile.pen_down_z = 2.;
        app.invalidate();
        app.rebuild();
        assert!(app.can_generate());
        assert!(app.generate_commands().unwrap().gcode.contains("G1 Z2.000"));
        assert!(app.generate_commands().unwrap().gcode.contains("G1 Z6.000"));
    }

    #[test]
    fn tabs_preserve_document_camera_selection_import_options_and_export_snapshot() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(30., 20.)], false)
            .unwrap();
        app.rebuild();
        app.frame.zoom = 2.25;
        app.frame.shift = Vec2::new(45., -12.);
        app.import_options.threshold = 87;
        app.selected = Some(Selection::Layer(0));
        app.inspect_gcode();
        let revision = app.revision;
        let history = app.undo.len();
        let snapshot = app.generate_commands().unwrap();
        let inspection_ptr = app.export_inspection.as_ref().unwrap() as *const ExportInspection;
        for workspace in [Workspace::Import, Workspace::Preview, Workspace::Edit] {
            app.switch_workspace(workspace);
            assert_eq!(app.revision, revision);
            assert_eq!(app.undo.len(), history);
            assert_eq!(app.selected, Some(Selection::Layer(0)));
            assert_eq!(app.import_options.threshold, 87);
            assert_eq!(app.frame.zoom, 2.25);
            assert_eq!(app.frame.shift, Vec2::new(45., -12.));
            assert!(app.can_generate());
            assert_eq!(app.generate_commands().unwrap().gcode, snapshot.gcode);
        }
        app.options.x = f64::NAN;
        app.invalidate();
        app.rebuild();
        for workspace in [Workspace::Edit, Workspace::Import, Workspace::Preview] {
            app.switch_workspace(workspace);
            assert!(!app.can_generate());
            assert!(
                app.generate_commands()
                    .unwrap_err()
                    .contains("Cannot export")
            );
        }
        assert_eq!(
            app.export_inspection.as_ref().unwrap() as *const ExportInspection,
            inspection_ptr
        );
    }

    #[test]
    fn deferred_export_does_not_reuse_old_commands_after_invalid_edit() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(30., 20.)], false)
            .unwrap();
        app.rebuild();
        assert!(app.can_generate());
        app.options.scale = f64::NAN;
        app.invalidate();
        app.request_generation();
        assert_eq!(app.pending_generation, Some(app.revision));
        app.rebuild();
        app.finish_pending_generation();
        assert!(app.pending_generation.is_none());
        assert!(app.output.is_none());
        assert!(app.status.contains("Cannot export"));
        assert!(app.export_inspection.is_none());
    }

    #[test]
    fn leaving_edit_cancels_only_the_uncommitted_move_or_scale() {
        for scale in [false, true] {
            for destination in [Workspace::Import, Workspace::Preview] {
                let mut app = Studio::default();
                app.add_mark(vec![Point::new(10., 10.), Point::new(22., 20.)], false)
                    .unwrap();
                app.rebuild();
                app.project_dirty = false;
                let revision = app.revision;
                let history = app.undo.len();
                let original = app.options.clone();
                let commands = app.generate_commands().unwrap();
                let bounds = app.placement_bounds().unwrap();
                app.placement_drag = Some(PlacementDrag {
                    bounds,
                    cursor_start: bounds[0],
                    handle: if scale {
                        PlacementHandle::Scale(bounds[2])
                    } else {
                        PlacementHandle::Move
                    },
                    layer: 0,
                    revision,
                    motion: if scale {
                        PlacementMotion::Scale(bounds[2], 1.5)
                    } else {
                        PlacementMotion::Move(Point::new(3., 5.))
                    },
                });
                assert!(!app.can_generate());
                app.switch_workspace(destination);
                assert!(app.placement_drag.is_none());
                assert_eq!(app.options, original);
                assert_eq!(app.revision, revision);
                assert_eq!(app.undo.len(), history);
                assert!(!app.project_dirty);
                assert!(app.can_generate());
                assert_eq!(app.generate_commands().unwrap().gcode, commands.gcode);
            }
        }
    }

    #[test]
    fn saved_preview_survives_edits_and_regeneration_uses_current_job() {
        let mut app = Studio::default();
        app.add_mark(vec![Point::new(10., 10.), Point::new(22., 20.)], false)
            .unwrap();
        app.rebuild();
        let saved_revision = app.revision;
        let commands = app.generate_commands().unwrap();
        app.open_gcode_snapshot(Some(PathBuf::from("saved.GCODE")), commands);
        app.switch_workspace(Workspace::Edit);
        app.options.x += 5.;
        app.invalidate();
        app.rebuild();
        app.switch_workspace(Workspace::Preview);
        let inspection = app.export_inspection.as_ref().unwrap();
        assert_eq!(inspection.revision, saved_revision);
        assert_eq!(inspection.title(), "Exported plot G-code");
        assert_eq!(
            inspection.path.as_ref().unwrap(),
            &PathBuf::from("saved.GCODE")
        );
        let ctx = egui::Context::default();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| app.preview_workspace(ui));
        });
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.job.text.contains("Snapshot of earlier commands"))));
        app.inspect_gcode();
        let inspection = app.export_inspection.as_ref().unwrap();
        assert_eq!(inspection.title(), "Generated plot G-code");
        assert_eq!(inspection.revision, app.revision);
        assert!(inspection.path.is_none());
    }

    #[test]
    fn narrow_workspace_leaves_room_for_the_canvas() {
        for width in [760., 900., 1240., 1920.] {
            let (left, right) = dock_widths(width);
            assert!(width - left - right >= 400.);
            let context = egui::Context::default();
            cyber::install(&context);
            let mut app = Studio::default();
            for workspace in [Workspace::Edit, Workspace::Import, Workspace::Preview] {
                app.switch_workspace(workspace);
                let output = context.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 560.))),
                        ..Default::default()
                    },
                    |ctx| app.update_ui(ctx),
                );
                assert!(!output.shapes.is_empty());
                assert!(
                    app.canvas_rect.width() >= 380.,
                    "{workspace:?}: {:?}",
                    app.canvas_rect
                );
            }
        }
    }
}
