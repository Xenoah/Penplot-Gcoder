//! Playback of this application's emitted absolute millimetre G1/G4 commands.
//! The unknown initial carriage move is intentionally not assigned a duration.
//! Unsupported commands/parameters reject playback instead of silently changing the coordinate contract.
use eframe::egui::Color32;
use penplot::{Origin, Point, Profile};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Position {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Position {
    pub fn lerp(self, end: Self, t: f64) -> Self {
        Self {
            x: self.x + (end.x - self.x) * t,
            y: self.y + (end.y - self.y) * t,
            z: self.z + (end.z - self.z) * t,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Draw,
    Travel,
    Lift,
    Lower,
    Dwell,
}
impl Kind {
    pub const ALL: [Self; 5] = [
        Self::Draw,
        Self::Travel,
        Self::Lift,
        Self::Lower,
        Self::Dwell,
    ];
    pub fn timeline_color(self) -> Color32 {
        self.color(Color32::from_rgb(69, 128, 207))
    }
    pub fn label(self, japanese: bool) -> &'static str {
        super::tr(
            japanese,
            match self {
                Self::Draw => "Draw",
                Self::Travel => "Travel",
                Self::Lift => "Lift",
                Self::Lower => "Lower",
                Self::Dwell => "Dwell",
            },
        )
    }
    pub fn color(self, ink: Color32) -> Color32 {
        match self {
            Self::Draw => ink,
            Self::Travel => Color32::from_rgb(209, 104, 20),
            Self::Lift => Color32::from_rgb(62, 184, 160),
            Self::Lower => Color32::from_rgb(211, 105, 182),
            Self::Dwell => Color32::from_rgb(184, 151, 54),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Motion {
    pub from: Position,
    pub to: Position,
    pub begin: f64,
    pub end: f64,
    pub line: usize,
    pub source: Range<usize>,
    pub kind: Kind,
    pub color: Color32,
    pub feed: f64,
}
impl Motion {
    pub fn position(&self, time: f64) -> Position {
        let fraction = if self.end > self.begin {
            ((time - self.begin) / (self.end - self.begin)).clamp(0., 1.)
        } else {
            1.
        };
        self.from.lerp(self.to, fraction)
    }
}

pub(crate) struct Simulation {
    pub bed: Point,
    pub moves: Vec<Motion>,
    pub duration: f64,
    pub down_count: usize,
    pub up_count: usize,
    pub paper_z: f64,
    pub max_z: f64,
    pub min_z: f64,
    pub initial: Option<Position>,
    pub unsupported_line: Option<usize>,
}
impl Simulation {
    pub fn from_commands(gcode: &str, profile: &Profile) -> Self {
        let bed = Point::new(profile.bed_x, profile.bed_y);
        let mut offset = Point::new(-profile.offset_x, -profile.offset_y);
        if profile.origin == Origin::Center {
            offset.x += bed.x * 0.5;
            offset.y += bed.y * 0.5;
        }
        let up = (profile.clearance_z() * 1000.).round() / 1000.;
        let paper_z = ((profile.pen_down_z + profile.offset_z) * 1000.).round() / 1000.;
        let mut result = Self {
            bed,
            moves: Vec::new(),
            duration: 0.,
            down_count: 0,
            up_count: 0,
            paper_z,
            max_z: up.max(paper_z),
            min_z: up.min(paper_z),
            initial: None,
            unsupported_line: None,
        };
        let Ok(plot_range) = profile.plot_command_range(gcode) else {
            return result.reject(1);
        };
        let (mut px, mut py, mut z, mut feed) = (None::<f64>, None::<f64>, None::<f64>, 0.);
        // The P1S fitting station and gauge Z are commanded before the operator pause.
        if let Some(j) = &profile.p1s_job {
            let station = j.station();
            let initial = Position {
                x: station.x + offset.x,
                y: station.y + offset.y,
                z: j.fitting_z(),
            };
            px = Some(initial.x);
            py = Some(initial.y);
            z = Some(initial.z);
            result.initial = Some(initial);
            result.max_z = result.max_z.max(initial.z);
        }
        let mut color = Color32::from_rgb(29, 60, 99);
        let mut start = 0;
        for (index, raw) in gcode.split_inclusive('\n').enumerate() {
            let line = raw.trim();
            let source = start..start + raw.trim_end().len();
            start += raw.len();
            if source.start < plot_range.start || source.start >= plot_range.end {
                continue;
            }
            if let Some(ink) = line.strip_prefix("; INK ") {
                if let Some([r, g, b]) = penplot::ink_rgb(ink) {
                    color = Color32::from_rgb(r, g, b);
                }
                continue;
            }
            let code = line.split(';').next().unwrap_or("").trim();
            if code.is_empty() {
                continue;
            }
            let mut words = code.split_ascii_whitespace();
            let command = words.next().unwrap_or("");
            // Only modes and planner settings emitted by this application's validated generator.
            if matches!(command, "G21" | "G90" | "M84") {
                if words.next().is_some() {
                    return result.reject(index + 1);
                }
                continue;
            }
            if matches!(command, "M201" | "M203" | "M204") {
                continue;
            }
            if !matches!(command, "G1" | "G4") {
                return result.reject(index + 1);
            }
            let mut x = None;
            let mut y = None;
            let mut next_z = None;
            let mut dwell_ms = None;
            let mut dwell_s = None;
            for word in words {
                let Some(value) = word
                    .get(1..)
                    .and_then(|n| n.parse::<f64>().ok())
                    .filter(|n| n.is_finite())
                else {
                    return result.reject(index + 1);
                };
                match (command, word.as_bytes()[0]) {
                    ("G1", b'X') => x = Some(value + offset.x),
                    ("G1", b'Y') => y = Some(value + offset.y),
                    ("G1", b'Z') => next_z = Some(value),
                    ("G1", b'F') if value > 0. => feed = value,
                    ("G4", b'P') if value >= 0. => dwell_ms = Some(value / 1000.),
                    ("G4", b'S') if value >= 0. => dwell_s = Some(value),
                    _ => return result.reject(index + 1),
                }
            }
            if dwell_ms.is_some() && dwell_s.is_some() {
                return result.reject(index + 1);
            }
            let dwell = dwell_ms.or(dwell_s).unwrap_or(0.);
            let before = px.zip(py).zip(z).map(|((x, y), z)| Position { x, y, z });
            if command == "G1" {
                if let Some(value) = x {
                    px = Some(value);
                }
                if let Some(value) = y {
                    py = Some(value);
                }
                if let Some(value) = next_z {
                    z = Some(value);
                    result.max_z = result.max_z.max(value);
                    result.min_z = result.min_z.min(value);
                }
            }
            let Some(to) = px.zip(py).zip(z).map(|((x, y), z)| Position { x, y, z }) else {
                continue;
            };
            result.initial.get_or_insert(to);
            let Some(from) = before else {
                continue;
            };
            let dx = to.x - from.x;
            let dy = to.y - from.y;
            let dz = to.z - from.z;
            let kind = if command == "G4" {
                Kind::Dwell
            } else if next_z.is_some() {
                if dz < 0. { Kind::Lower } else { Kind::Lift }
            } else if to.z >= up {
                Kind::Travel
            } else {
                Kind::Draw
            };
            let seconds = if command == "G4" {
                dwell
            } else if feed > 0. {
                (dx * dx + dy * dy + dz * dz).sqrt() * 60. / feed
            } else {
                0.
            };
            if x.is_some() || y.is_some() {
                if kind == Kind::Draw {
                    result.down_count += 1;
                } else {
                    result.up_count += 1;
                }
            }
            // No-op Z commands do not create fake lifts.
            if seconds <= 0. {
                continue;
            }
            let end = result.duration + seconds;
            result.moves.push(Motion {
                from,
                to,
                begin: result.duration,
                end,
                line: index + 1,
                source,
                kind,
                color,
                feed,
            });
            result.duration = end;
        }
        result
    }
    fn reject(mut self, line: usize) -> Self {
        self.moves.clear();
        self.initial = None;
        self.duration = 0.;
        self.down_count = 0;
        self.up_count = 0;
        self.unsupported_line = Some(line);
        self
    }

    /// Ordered layout at configured speeds, illustrative 3 mm lift, no machine commands.
    pub fn from_layout(strokes: &[penplot::Stroke], profile: &Profile) -> Self {
        let mut result = Self {
            bed: Point::new(profile.bed_x, profile.bed_y),
            moves: Vec::new(),
            duration: 0.,
            down_count: 0,
            up_count: 0,
            paper_z: 0.,
            max_z: 3.,
            min_z: 0.,
            initial: None,
            unsupported_line: None,
        };
        let mut previous = None;
        for (index, stroke) in strokes.iter().enumerate() {
            let Some(first) = stroke.points.first() else {
                continue;
            };
            if stroke.points.len() < 2 {
                continue;
            }
            let ink = penplot::ink_rgb(&stroke.layer).unwrap_or([29, 60, 99]);
            let color = Color32::from_rgb(ink[0], ink[1], ink[2]);
            let raised = Position {
                x: first.x,
                y: first.y,
                z: 3.,
            };
            result.initial.get_or_insert(raised);
            let mut cursor = previous.unwrap_or(raised);
            let mut add = |to: Position, kind: Kind| {
                let distance = ((to.x - cursor.x).powi(2)
                    + (to.y - cursor.y).powi(2)
                    + (to.z - cursor.z).powi(2))
                .sqrt();
                if distance > 0. {
                    let speed = match kind {
                        Kind::Draw => profile.draw_speed,
                        Kind::Travel => profile.travel_speed,
                        Kind::Lift => profile.pen_up_speed,
                        Kind::Lower => profile.pen_down_speed,
                        Kind::Dwell => unreachable!(),
                    };
                    // Invalid profile values must not create a misleading animation.
                    if !speed.is_finite() || speed <= 0. {
                        return;
                    }
                    let seconds = distance / speed;
                    result.moves.push(Motion {
                        from: cursor,
                        to,
                        begin: result.duration,
                        end: result.duration + seconds,
                        line: index + 1,
                        source: 0..0,
                        kind,
                        color,
                        feed: speed * 60.,
                    });
                    result.duration += seconds;
                    if kind == Kind::Draw {
                        result.down_count += 1;
                    }
                    if kind == Kind::Travel {
                        result.up_count += 1;
                    }
                }
                cursor = to;
            };
            add(raised, Kind::Travel);
            add(Position { z: 0., ..raised }, Kind::Lower);
            for p in stroke
                .points
                .iter()
                .skip(1)
                .chain(stroke.closed.then_some(first))
            {
                add(
                    Position {
                        x: p.x,
                        y: p.y,
                        z: 0.,
                    },
                    Kind::Draw,
                );
            }
            let last = if stroke.closed {
                first
            } else {
                stroke.points.last().unwrap()
            };
            add(
                Position {
                    x: last.x,
                    y: last.y,
                    z: 3.,
                },
                Kind::Lift,
            );
            previous = Some(cursor);
        }
        result
    }
    pub fn current(&self, time: f64) -> Option<&Motion> {
        let index = self.moves.partition_point(|m| m.end <= time);
        self.moves.get(index).or_else(|| self.moves.last())
    }
    pub fn position(&self, time: f64) -> Option<Position> {
        self.current(time)
            .map(|m| m.position(time))
            .or(self.initial)
    }
}

#[derive(Default)]
pub(crate) struct Player {
    pub time: f64,
    pub playing: bool,
    pub speed: f64,
}
impl Player {
    pub fn new(duration: f64) -> Self {
        Self {
            time: duration,
            playing: false,
            speed: 1.,
        }
    }
    pub fn toggle(&mut self, duration: f64) {
        if !self.playing && self.time >= duration {
            self.time = 0.;
        }
        self.playing = !self.playing && duration > 0.;
    }
    pub fn seek(&mut self, time: f64, duration: f64) {
        self.time = time.clamp(0., duration);
        self.playing = false;
    }
    pub fn advance(&mut self, dt: f64, duration: f64) {
        if self.playing && dt.is_finite() && dt > 0. && self.speed.is_finite() && self.speed > 0. {
            self.time = (self.time + dt * self.speed).min(duration);
            if self.time >= duration {
                self.playing = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stroke(points: &[(f64, f64)], layer: &str) -> penplot::Stroke {
        penplot::Stroke {
            points: points.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            closed: false,
            filled: false,
            group: 0,
            layer: layer.into(),
        }
    }
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-8, "{a} != {b}");
    }

    #[test]
    fn layout_uses_each_configured_speed_without_emitting_machine_commands() {
        let strokes = vec![
            penplot::Stroke {
                points: vec![Point::new(10., 10.), Point::new(20., 10.)],
                layer: "Ink:#000000".into(),
                group: 0,
                closed: false,
                filled: false,
            },
            penplot::Stroke {
                points: vec![Point::new(30., 10.), Point::new(50., 10.)],
                layer: "Ink:#000000".into(),
                group: 1,
                closed: false,
                filled: false,
            },
        ];
        let mut profile = Profile::for_machine(penplot::MachinePreset::BambuP1s);
        let initial = Simulation::from_layout(&strokes, &profile);
        profile.draw_speed *= 2.;
        profile.travel_speed *= 2.;
        profile.pen_up_speed *= 2.;
        profile.pen_down_speed *= 2.;
        let faster = Simulation::from_layout(&strokes, &profile);
        near(faster.duration * 2., initial.duration);
        assert_eq!(faster.moves.len(), initial.moves.len());
        for (a, b) in faster.moves.iter().zip(&initial.moves) {
            assert_eq!(a.from, b.from);
            assert_eq!(a.to, b.to);
            near(a.feed, b.feed * 2.);
        }
        assert!(profile.export_blocker().is_some());
    }

    #[test]
    fn emitted_commands_drive_xyz_feed_dwell_and_source_line() {
        let gcode = "; initial position unknown\nG21\nG90\nG1 Z5.000 F120.000\nG1 X10.000 Y20.000 F1200.000\nG1 Z2.000 F120.000\nG4 P200\nG1 X20.000 Y20.000 F600.000\nG4 P300\nG1 Z5.000 F120.000\nG1 X30.000 Y20.000 F1200.000\n";
        let s = Simulation::from_commands(gcode, &Profile::default());
        assert_eq!(
            s.moves.iter().map(|m| m.kind).collect::<Vec<_>>(),
            [
                Kind::Lower,
                Kind::Dwell,
                Kind::Draw,
                Kind::Dwell,
                Kind::Lift,
                Kind::Travel
            ]
        );
        near(s.duration, 5.);
        let p = s.position(0.75).unwrap();
        near(p.z, 3.5);
        near(p.x, 10.);
        let p = s.position(2.2).unwrap();
        near(p.x, 15.);
        near(p.y, 20.);
        near(p.z, 2.);
        assert_eq!(s.current(1.6).unwrap().kind, Kind::Dwell);
        let m = s.current(2.2).unwrap();
        assert_eq!(m.line, 8);
        assert_eq!(&gcode[m.source.clone()], "G1 X20.000 Y20.000 F600.000");
        near(s.position(s.duration).unwrap().x, 30.);
        near(s.position(s.duration).unwrap().z, 5.);
        assert_eq!((s.down_count, s.up_count), (1, 1));
    }

    #[test]
    fn generated_center_offsets_colors_and_curves_match_commands() {
        let mut profile = Profile::default();
        profile.origin = Origin::Center;
        profile.offset_x = 0.25;
        profile.offset_y = -0.125;
        profile.offset_z = 0.8;
        profile.touchdown_delay = 31;
        profile.liftup_delay = 25;
        let paths = [
            stroke(&[(5.1234, 5.), (10., 10.)], "#000000"),
            stroke(&[(30., 10.), (35., 5.)], "#DC4848"),
            stroke(&[(40., 5.), (45., 10.)], "#377DE1"),
        ];
        let plot = penplot::generate_with_travel(&paths, &profile, true).unwrap();
        let s = Simulation::from_commands(&plot.gcode, &profile);
        assert_eq!(
            s.moves
                .iter()
                .filter(|m| m.kind == Kind::Draw)
                .map(|m| m.color)
                .collect::<Vec<_>>(),
            [
                Color32::BLACK,
                Color32::from_rgb(220, 72, 72),
                Color32::from_rgb(55, 125, 225)
            ]
        );
        near(
            s.moves
                .iter()
                .find(|m| m.kind == Kind::Draw)
                .unwrap()
                .from
                .x,
            5.123,
        );
        assert_eq!(s.down_count, 3);
        for p in &plot.curved_travel[0].paper_points {
            assert!(
                s.moves.iter().any(|m| m.kind == Kind::Travel
                    && (m.to.x - p.x).abs() < 1e-8
                    && (m.to.y - p.y).abs() < 1e-8)
                    || s.moves
                        .iter()
                        .any(|m| (m.from.x - p.x).abs() < 1e-8 && (m.from.y - p.y).abs() < 1e-8)
            );
        }
        assert!((s.duration - plot.seconds).abs() < 0.001);
        for m in &s.moves {
            assert_eq!(
                &plot.gcode[m.source.clone()],
                plot.gcode.lines().nth(m.line - 1).unwrap()
            );
        }
    }

    #[test]
    fn full_large_route_is_seekable_without_sampling_time_or_position() {
        let mut g = String::from("G21\nG90\nG1 Z5 F120\nG1 X0 Y0 F600\nG1 Z2 F120\n");
        for i in 1..=30001 {
            g.push_str(&format!("G1 X{} Y0 F600\n", i as f64 / 1000.));
        }
        let s = Simulation::from_commands(&g, &Profile::default());
        assert_eq!(s.down_count, 30001);
        assert_eq!(s.moves.len(), 30002);
        let m = &s.moves[25000];
        let t = (m.begin + m.end) * 0.5;
        near(s.position(t).unwrap().x, (m.from.x + m.to.x) * 0.5);
        assert_eq!(s.current(t).unwrap().line, m.line);
        near(s.duration, 1.5 + 3.0001);
    }

    #[test]
    fn slow_frames_use_elapsed_time_and_reject_invalid_clock_deltas() {
        let mut p = Player::new(30.);
        p.toggle(30.);
        p.advance(0.5, 30.);
        near(p.time, 0.5);
        p.speed = 2.;
        p.advance(2., 30.);
        near(p.time, 4.5);
        for dt in [0., -1., f64::NAN, f64::INFINITY] {
            p.advance(dt, 30.);
            near(p.time, 4.5);
        }
        p.toggle(30.);
        p.advance(100., 30.);
        near(p.time, 4.5);
        p.toggle(30.);
        p.advance(100., 30.);
        near(p.time, 30.);
        assert!(!p.playing);
    }

    #[test]
    fn single_axis_moves_dwell_seconds_and_unicode_comments_are_safe() {
        let gcode =
            "G21\nG90\nG1 Z2 F60\nG1 X10\nG1 Y20\nG1 X12; note\nG1 Y23\nG4 S0.5\n; 画像\nG4 P250\n";
        let s = Simulation::from_commands(gcode, &Profile::default());
        assert_eq!(s.unsupported_line, None);
        assert_eq!(s.down_count, 2);
        near(s.duration, 5.75);
        near(s.position(s.duration).unwrap().x, 12.);
        near(s.position(s.duration).unwrap().y, 23.);
        assert_eq!(
            s.moves.iter().map(|m| m.kind).collect::<Vec<_>>(),
            [Kind::Draw, Kind::Draw, Kind::Dwell, Kind::Dwell]
        );
    }

    #[test]
    fn unsupported_modes_and_malformed_words_disable_the_entire_simulation() {
        let prefix = "G1 Z2 F600\nG1 X10 Y10\nG1 X20 Y10\n";
        for bad in [
            "G0 X30",
            "G91",
            "G92 X0",
            "G20",
            "G2 X30 Y20 I1 J2",
            "M206 X2",
            "G1 日本語",
            "G1 XNaN",
            "G1 Xinf",
            "G1 F0",
            "G4 S1 P1000",
            "G4 S-1",
        ] {
            let text = format!("{prefix}{bad}\nG1 X30 Y10\n");
            let s = Simulation::from_commands(&text, &Profile::default());
            assert_eq!(s.unsupported_line, Some(4), "{bad}");
            assert!(s.moves.is_empty());
            assert!(s.position(0.).is_none());
            near(s.duration, 0.);
        }
    }

    #[test]
    fn playback_pause_seek_speed_and_end_do_not_skip_time() {
        let mut p = Player::new(2.);
        p.toggle(2.);
        assert_eq!(p.time, 0.);
        p.advance(0.05, 2.);
        near(p.time, 0.05);
        p.speed = 2.;
        p.advance(0.05, 2.);
        near(p.time, 0.15);
        p.toggle(2.);
        p.advance(0.1, 2.);
        near(p.time, 0.15);
        p.seek(1.9, 2.);
        assert!(!p.playing);
        p.toggle(2.);
        p.advance(0.1, 2.);
        near(p.time, 2.);
        assert!(!p.playing);
        p.toggle(2.);
        near(p.time, 0.);
        p.seek(-1., 2.);
        near(p.time, 0.);
    }
    #[test]
    fn aries_playback_uses_original_line_numbers_and_paper_coordinates_without_fake_homing() {
        let mut p = Profile::for_machine(penplot::MachinePreset::VoxelabAries);
        p.pen_down_z = 12.;
        p.pen_up_z = 16.;
        let job = p.aries_job.as_mut().unwrap();
        job.home_before_run = true;
        job.park_after_run = true;
        let strokes = vec![penplot::Stroke {
            points: vec![Point::new(90., 100.), Point::new(110., 100.)],
            layer: "Ink:#000000".into(),
            group: 0,
            closed: false,
            filled: false,
        }];
        {
            let output = penplot::generate_with_travel(&strokes, &p, false).unwrap();
            let s = Simulation::from_commands(&output.gcode, &p);
            assert_eq!(s.unsupported_line, None);
            near(s.duration, output.seconds);
            assert_eq!(s.down_count, 1);
            for m in &s.moves {
                assert_eq!(
                    &output.gcode[m.source.clone()],
                    output.gcode.lines().nth(m.line - 1).unwrap()
                );
                assert!((90.0..=110.0).contains(&m.to.x));
                near(m.to.y, 100.);
                assert!((12.0..=16.0).contains(&m.to.z));
            }
        }
    }
}
