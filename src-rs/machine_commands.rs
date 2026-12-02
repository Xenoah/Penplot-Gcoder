//! Last commanded targets in Studio's generated file. Store only changes so seeking
//! backwards costs the same as seeking forwards and needs no firmware assumptions.
use super::tr;
use eframe::egui;
use penplot::Profile;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PenTarget {
    #[default]
    Unknown,
    Draw,
    Lift,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Targets {
    pen: PenTarget,
    absolute: bool,
    fan_off: bool,
    nozzle_off: bool,
    bed_off: bool,
    motors_released: bool,
    fitting_pauses: u8,
    last_home_move: Option<&'static str>,
}

pub(super) struct MachineCommands {
    changes: Vec<(usize, Targets)>,
    printer: &'static str,
    home_park: Option<(bool, bool)>,
    planner: Option<bool>,
}

impl MachineCommands {
    pub(super) fn new(profile: &Profile, verified: Option<&str>) -> Self {
        let mut result = Self {
            changes: Vec::new(),
            printer: profile.printer_name(),
            home_park: profile
                .aries_job
                .as_ref()
                .map(|j| (j.home_before_run, j.park_after_run)),
            planner: profile.k9_start_gcode.as_ref().map(|p| p.enabled),
        };
        let Some(source) = verified else {
            return result;
        };
        let down = ((profile.pen_down_z + profile.offset_z) * 1000.).round() / 1000.;
        let up = (profile.clearance_z() * 1000.).round() / 1000.;
        let mut state = Targets::default();
        for (index, raw) in source.lines().enumerate() {
            let code = raw.split(';').next().unwrap_or_default().trim();
            let before = state;
            let mut words = code.split_ascii_whitespace();
            match words.next() {
                Some("G90") => state.absolute = true,
                Some("G1") => {
                    state.motors_released = false;
                    if (profile.p1s_job.is_none() || state.fitting_pauses == 1)
                        && let Some(z) =
                            words.find_map(|w| w.strip_prefix('Z')?.parse::<f64>().ok())
                    {
                        state.pen = if z == down {
                            PenTarget::Draw
                        } else if z >= up {
                            PenTarget::Lift
                        } else {
                            PenTarget::Other
                        };
                    }
                }
                Some(command @ ("G28" | "M132" | "G161" | "G162"))
                    if result.home_park.is_some() =>
                {
                    match command {
                        "G28" if words.clone().next().is_none() => {
                            state.last_home_move = Some("G28")
                        }
                        "G28" => state.last_home_move = Some("G28 X Y"),
                        "G161" => state.last_home_move = Some("G161 X Y"),
                        "G162" => state.last_home_move = Some("G162 Z"),
                        _ => {}
                    }
                    if words.clone().next().is_none() || words.any(|w| w == "Z") {
                        state.pen = PenTarget::Unknown;
                    }
                    state.motors_released = false;
                }
                Some("G28") if profile.p1s_job.is_some() => {
                    state.pen = PenTarget::Unknown;
                    state.last_home_move = Some("G28");
                    // Firmware-internal temperature behavior during homing is unknown.
                    state.nozzle_off = false;
                    state.bed_off = false;
                }
                Some(_) if profile.p1s_job.is_some() => match code {
                    "M104 S0" => state.nozzle_off = true,
                    "M140 S0" => state.bed_off = true,
                    "M400 U1" => {
                        state.fitting_pauses += 1;
                        state.pen = PenTarget::Unknown;
                    }
                    _ => {}
                },
                Some("M84") if words.next().is_none() => {
                    state.motors_released = true;
                    state.pen = PenTarget::Unknown;
                }
                // These exact commands are emitted by the validated FlashPrint wrapper.
                Some(_) if result.home_park.is_some() => match code {
                    "M104 S0 T0" => state.nozzle_off = true,
                    "M140 S0 T0" => state.bed_off = true,
                    "M107" => state.fan_off = true,
                    _ => {}
                },
                _ => {}
            }
            if state != before {
                result.changes.push((index + 1, state));
            }
        }
        result
    }

    fn at(&self, line: usize) -> Targets {
        let end = self.changes.partition_point(|(source, _)| *source <= line);
        self.changes[..end]
            .last()
            .map(|entry| entry.1)
            .unwrap_or_default()
    }

    pub(super) fn pen_target_known(&self, line: usize) -> bool {
        self.at(line).pen != PenTarget::Unknown
    }

    pub(super) fn show(&self, ui: &mut egui::Ui, line: Option<usize>, unsupported: bool, ja: bool) {
        let state = self.at(line.unwrap_or(0));
        let unknown = tr(ja, "Unknown");
        let setting = |on| if on { "ON" } else { "OFF" };
        ui.horizontal_wrapped(|ui| {
            ui.strong(self.printer);
            if let Some(line) = line {
                ui.label(format!("{} {line}", tr(ja, "Command targets at line")));
            } else {
                ui.weak(tr(
                    ja,
                    if unsupported {
                        "Command state unavailable"
                    } else {
                        "No machine commands to inspect"
                    },
                ));
            }
            if let Some((home, park)) = self.home_park {
                ui.weak(format!(
                    "{} · {} {} / {} {}",
                    tr(ja, "Preset"),
                    tr(ja, "Home"),
                    setting(home),
                    tr(ja, "Park"),
                    setting(park)
                ));
            }
            if state.fitting_pauses > 0 {
                ui.label(tr(
                    ja,
                    if state.fitting_pauses == 1 {
                        "Last pause: fit holder"
                    } else {
                        "Last pause: remove holder"
                    },
                ));
            }
            if let Some(command) = state.last_home_move {
                ui.label(format!("{} · {command}", tr(ja, "Last home/park command")));
            }
            if let Some(on) = self.planner {
                ui.weak(format!(
                    "{} · {} {}",
                    tr(ja, "Preset"),
                    tr(ja, "Planner preamble"),
                    setting(on)
                ));
            }
        });
        if line.is_none() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let pen = match state.pen {
                PenTarget::Unknown => unknown,
                PenTarget::Draw => tr(ja, "Down"),
                PenTarget::Lift => tr(ja, "Up"),
                PenTarget::Other => tr(ja, "Intermediate Z"),
            };
            let off = |known| if known { "OFF" } else { unknown };
            for (label, value) in [
                ("Pen target", pen),
                ("Print fan", off(state.fan_off)),
                ("Nozzle target", off(state.nozzle_off)),
                ("Bed target", off(state.bed_off)),
                ("Motors", off(state.motors_released)),
                ("Absolute XYZ", if state.absolute { "ON" } else { unknown }),
            ] {
                ui.label(tr(ja, label));
                if value == unknown {
                    ui.weak(value);
                } else {
                    ui.colored_label(crate::cyber::CYAN, value);
                }
                ui.add_space(5.);
            }
        })
        .response
        .on_hover_text(tr(
            ja,
            "File commands only. Unknown means no established target. No live printer connection.",
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penplot::{MachinePreset, Point, Stroke};

    #[test]
    fn p1s_commands_restore_unknown_during_homing_and_follow_both_operator_pauses() {
        let mut p = Profile::for_machine(MachinePreset::BambuP1s);
        p.pen_down_z = 5.;
        p.pen_up_z = 9.;
        p.p1s_job = Some(penplot::P1sJob {
            measured: true,
            setup_verified: true,
            contact_z: 6.,
            station_x: 128.,
            station_y: 90.,
            left: 10.,
            right: 10.,
            front: 20.,
            back: 10.,
        });
        let path = Stroke {
            points: vec![Point::new(100., 100.), Point::new(140., 100.)],
            closed: false,
            filled: false,
            group: 0,
            layer: "ink".into(),
        };
        let output = penplot::generate(&[path], &p).unwrap();
        let g = &output.gcode;
        let sim = super::super::Simulation::from_commands(g, &p);
        assert_eq!(sim.unsupported_line, None);
        assert!((output.seconds - sim.duration).abs() < 1e-7);
        assert!(g.contains("G1 Z9.000 F60.000"));
        let start = sim.initial.unwrap();
        assert_eq!((start.x, start.y, start.z), (128., 90., 16.));
        assert_eq!(sim.moves.last().unwrap().to, start);
        let states = MachineCommands::new(&p, Some(g));
        let row = |s: &str| g.lines().position(|l| l == s).unwrap() + 1;
        let pauses: Vec<_> = g
            .lines()
            .enumerate()
            .filter_map(|(i, l)| (l == "M400 U1").then_some(i + 1))
            .collect();
        assert!(states.at(row("G28") - 1).nozzle_off);
        assert!(!states.at(row("G28")).nozzle_off);
        assert!(states.at(pauses[0]).nozzle_off && states.at(pauses[0]).bed_off);
        assert!(!states.at(pauses[0]).fan_off && !states.at(pauses[1]).motors_released);
        assert_eq!(states.at(pauses[0]).fitting_pauses, 1);
        assert_eq!(states.at(pauses[1]).fitting_pauses, 2);
        assert_eq!(states.at(pauses[1]).pen, PenTarget::Unknown);
        assert_eq!(states.at(row("G1 Z5.000 F60.000")).pen, PenTarget::Draw);
        assert_eq!(states.at(pauses[0] - 1).fitting_pauses, 0);
    }
    #[test]
    fn aries_wrapper_transitions_and_reverse_queries() {
        let mut p = Profile::for_machine(MachinePreset::VoxelabAries);
        p.pen_down_z = 4.;
        p.pen_up_z = 9.;
        p.offset_z = 0.4;
        p.aries_job.as_mut().unwrap().home_before_run = true;
        p.aries_job.as_mut().unwrap().park_after_run = true;
        let path = Stroke {
            points: vec![Point::new(50., 60.), Point::new(80., 70.)],
            closed: false,
            filled: false,
            group: 0,
            layer: "ink".into(),
        };
        let g = penplot::generate(&[path], &p).unwrap().gcode;
        let states = MachineCommands::new(&p, Some(&g));
        let row = |s: &str| g.lines().position(|l| l.starts_with(s)).unwrap() + 1;
        assert!(states.at(row("M104")).nozzle_off);
        assert!(!states.at(row("M104")).bed_off);
        assert!(states.at(row("M140")).bed_off);
        assert!(states.at(row("M107")).fan_off);
        assert_eq!(states.at(row("G1 Z50")).pen, PenTarget::Lift);
        assert_eq!(states.at(row("G161 X Y")).pen, PenTarget::Lift);
        assert_eq!(states.at(row("G1 Z4.400")).pen, PenTarget::Draw);
        assert_eq!(states.at(row("G162 Z") - 1).pen, PenTarget::Lift);
        assert_eq!(states.at(row("G162 Z")).last_home_move, Some("G162 Z"));
        assert_eq!(states.at(g.lines().count()).last_home_move, Some("G28 X Y"));
        assert_eq!(states.at(g.lines().count()).pen, PenTarget::Unknown);
        assert!(!states.at(g.lines().count()).motors_released);
        assert_eq!(states.at(row("M104") - 1), Targets::default());
    }
}
