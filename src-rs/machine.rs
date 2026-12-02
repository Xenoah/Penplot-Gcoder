//! Deterministic, offline G-code export with explicit machine-specific setup options.
use crate::{Point, Stroke};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Write as _;

const SCHEMA: u32 = 1;
const MAX_PROFILE_BYTES: usize = 256 * 1024;
const MAX_POINTS: usize = 1_000_000;
const MAX_CURVE_EXTRA_POINTS: usize = 50_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    #[default]
    LeftBottom,
    Center,
}

/// Hardware families whose output restrictions must survive JSON/project saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachinePreset {
    BambuP1s,
    VoxelabAries,
}

impl MachinePreset {
    pub const fn name(self) -> &'static str {
        match self {
            Self::BambuP1s => "Bambu Lab P1S",
            Self::VoxelabAries => "Voxelab Aries",
        }
    }

    pub const fn nominal_size_mm(self) -> f64 {
        match self {
            Self::BambuP1s => 256.0,
            Self::VoxelabAries => 200.0,
        }
    }

    pub const fn notice(self) -> &'static str {
        match self {
            Self::BambuP1s => {
                "P1S 0.4 mm / removable holder. Measure the setup for experimental .gcode.3mf output. Begin with the pen and holder removed."
            }
            Self::VoxelabAries => {
                "Experimental FlashPrint cold pen job. New presets use center XY. Measure contact/clearance Z; optional homing/parking are outside the simulated plot. Hardware execution is unverified."
            }
        }
    }
}

/// A reviewable K9-only planner preamble. It is not a general G-code macro.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct K9StartGcode {
    pub enabled: bool,
    pub code: String,
}

impl Default for K9StartGcode {
    fn default() -> Self {
        Self {
            enabled: false,
            code: "M203 X100 Y100\nM201 X200 Y200\nM204 P100 T200".into(),
        }
    }
}

impl K9StartGcode {
    const MAX_BYTES: usize = 1024;

    /// Canonicalize output; never emit unparsed user text, comments, or whitespace.
    fn commands(&self) -> Result<String, String> {
        if self.code.len() > Self::MAX_BYTES {
            return Err("K9 start G-code exceeds 1024 bytes".into());
        }
        let mut out = String::new();
        if !self.enabled {
            return Ok(out);
        }
        let mut seen = [false; 3];
        for (index, raw) in self.code.lines().enumerate() {
            let line = raw.split(';').next().unwrap_or_default();
            let mut tokens = line.split_ascii_whitespace();
            let Some(command) = tokens.next() else {
                continue;
            };
            let fail = |why: &str| format!("K9 start G-code line {}: {why}", index + 1);
            let (slot, allowed, limit) = match command {
                "M203" => (0, *b"XY", 100),
                "M201" => (1, *b"XY", 200),
                "M204" => (2, *b"PT", 200),
                _ => return Err(fail("only M203 X/Y, M201 X/Y and M204 P/T are allowed")),
            };
            if std::mem::replace(&mut seen[slot], true) {
                return Err(fail("each command may appear once"));
            }
            let mut supplied = [false; 2];
            out.push_str(command);
            for token in tokens {
                let (letter, digits) = token
                    .as_bytes()
                    .split_first()
                    .ok_or_else(|| fail("missing parameter"))?;
                let axis = allowed
                    .iter()
                    .position(|allowed| allowed == letter)
                    .ok_or_else(|| fail("unexpected parameter; use space-separated X/Y or P/T"))?;
                if std::mem::replace(&mut supplied[axis], true) {
                    return Err(fail("duplicate parameter"));
                }
                let value = (!digits.is_empty() && digits.iter().all(u8::is_ascii_digit))
                    .then(|| token[1..].parse::<u16>().ok())
                    .flatten()
                    .filter(|value| (1..=limit).contains(value))
                    .ok_or_else(|| fail(&format!("use an integer from 1 to {limit}")))?;
                write!(&mut out, " {}{value}", char::from(*letter)).expect("writing to String");
            }
            if !supplied.into_iter().any(|present| present) {
                return Err(fail("at least one parameter is required"));
            }
            out.push('\n');
        }
        if out.is_empty() {
            return Err("K9 start G-code is enabled but contains no commands".into());
        }
        Ok(out)
    }
}

/// Paper coordinates are always left-bottom based. Center origin subtracts
/// half the bed size from the commanded X/Y after adding the pen offsets.
/// Limits and Z values are user-measured, never inferred from a firmware name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    version: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_preset: Option<MachinePreset>,
    pub bed_x: f64,
    pub bed_y: f64,
    pub max_z: f64,
    pub origin: Origin,
    pub offset_x: f64,
    pub offset_y: f64,
    /// Added to both absolute Z heights; never a relative lift distance.
    pub offset_z: f64,
    /// Clearance target in mm from the homed/active Z origin, before offset_z.
    pub pen_up_z: f64,
    /// Drawing/contact target in mm from the same origin, before offset_z.
    pub pen_down_z: f64,
    /// All speeds in the profile are in mm/s; emitted G-code F is mm/min.
    pub draw_speed: f64,
    pub travel_speed: f64,
    pub pen_up_speed: f64,
    pub pen_down_speed: f64,
    pub touchdown_delay: u32,
    pub liftup_delay: u32,
    /// K9-only lift above Draw Z, emitted as an absolute Z target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub k9_lift_mm: Option<f64>,
    /// Presence marks the explicit K9 planner-preamble option, including while disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub k9_start_gcode: Option<K9StartGcode>,
    /// Explicit FlashPrint cold-job dialect; absent in pre-0.18 saved profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aries_job: Option<crate::AriesJob>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p1s_job: Option<crate::P1sJob>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            version: SCHEMA,
            name: "Demo (measure before use)".to_owned(),
            machine_preset: None,
            bed_x: 100.0,
            bed_y: 100.0,
            max_z: 10.0,
            origin: Origin::LeftBottom,
            offset_x: 0.0,
            offset_y: 0.0,
            offset_z: 0.0,
            pen_up_z: 5.0,
            pen_down_z: 2.0,
            draw_speed: 10.0,
            travel_speed: 20.0,
            pen_up_speed: 2.0,
            pen_down_speed: 2.0,
            touchdown_delay: 0,
            liftup_delay: 0,
            k9_lift_mm: None,
            k9_start_gcode: None,
            aries_job: None,
            p1s_job: None,
        }
    }
}

impl Profile {
    const K9_NAME: &'static str = "EasyThreed K9 (manual HOME; measure before use)";

    pub fn printer_name(&self) -> &'static str {
        match self.machine_preset {
            Some(preset) => preset.name(),
            None if self.k9_start_gcode.is_some() => "EasyThreed K9",
            None => "Custom Cartesian",
        }
    }

    /// Restore the editor for a prior built-in K9 profile without changing calibrated values.
    pub(crate) fn restore_k9_editor(&mut self) {
        if self.machine_preset.is_none()
            && self.k9_start_gcode.is_none()
            && self.name == Self::K9_NAME
        {
            self.k9_start_gcode = Some(K9StartGcode::default());
        }
    }

    /// The bed and all motion values are starting points, not verified K9 limits.
    pub fn k9() -> Self {
        Self {
            name: Self::K9_NAME.to_owned(),
            k9_start_gcode: Some(K9StartGcode::default()),
            travel_speed: 40.0,
            draw_speed: 30.0,
            pen_down_speed: 1.0,
            liftup_delay: 30,
            k9_lift_mm: Some(2.0),
            ..Self::default()
        }
    }

    pub fn for_machine(preset: MachinePreset) -> Self {
        let size = preset.nominal_size_mm();
        Self {
            name: preset.name().to_owned(),
            origin: if preset == MachinePreset::VoxelabAries {
                Origin::Center
            } else {
                Origin::LeftBottom
            },
            p1s_job: (preset == MachinePreset::BambuP1s).then(crate::P1sJob::default),
            aries_job: (preset == MachinePreset::VoxelabAries).then(crate::AriesJob::default),
            machine_preset: Some(preset),
            draw_speed: 15.0,
            pen_down_speed: 1.0,
            bed_x: size,
            bed_y: size,
            max_z: if preset == MachinePreset::BambuP1s {
                250.0 // printable_height in the supplied Bambu Studio P1S job
            } else {
                size
            },
            // Equal zero is an explicit "unmeasured" state, not a commandable
            // tool position. Do not copy a K9 or illustrative gap.
            pen_up_z: 0.0,
            pen_down_z: 0.0,
            ..Self::default()
        }
    }

    /// The preset percentages use the configured XY travel and Z lift speeds
    /// as separate 100% references, never the printer's advertised maximum.
    pub fn reset_speed_ratios(&mut self) {
        self.draw_speed = self.travel_speed * 0.75;
        self.pen_down_speed = self.pen_up_speed * 0.5;
    }

    /// Effective clearance, expressed from machine zero including its common offset.
    pub fn clearance_z(&self) -> f64 {
        self.k9_lift_mm
            .map_or(self.pen_up_z, |lift| self.pen_down_z + lift)
            + self.offset_z
    }

    fn has_unmeasured_z(&self) -> bool {
        self.machine_preset.is_some()
            && self.pen_up_z == 0.0
            && self.pen_down_z == 0.0
            && self.offset_z == 0.0
    }

    /// Same gate in Studio, CLI and the public G-code generator.
    pub fn export_blocker(&self) -> Option<&'static str> {
        match self.machine_preset {
            Some(MachinePreset::BambuP1s) => match &self.p1s_job {
                Some(j) if j.measured && !j.valid_measurements(self) => {
                    Some(crate::p1s::INVALID_SETUP)
                }
                Some(j) if j.measured && j.setup_verified => None,
                Some(j) if j.measured => Some(crate::p1s::NEED_SETUP_CHECK),
                _ => Some(crate::p1s::NEED_MEASUREMENTS),
            },
            Some(MachinePreset::VoxelabAries) if self.has_unmeasured_z() => {
                Some("Enter measured Draw Z and Clearance Z before exporting for Voxelab Aries.")
            }
            _ => None,
        }
    }

    /// Command bytes modeled by playback. A vendor wrapper is accepted only if it
    /// exactly matches this profile and the rounded plot body it surrounds.
    pub fn plot_command_range(&self, gcode: &str) -> Result<std::ops::Range<usize>, String> {
        if self.machine_preset == Some(MachinePreset::BambuP1s) {
            crate::p1s::inspect(gcode, self, |_, _| {})
        } else if self.aries_job.is_some() {
            crate::aries::plot_range(gcode, self)
        } else {
            Ok(0..gcode.len())
        }
    }

    pub fn from_json(text: &str) -> Result<(Self, Vec<String>), String> {
        if text.len() > MAX_PROFILE_BYTES {
            return Err("Profile exceeds 256 KiB".into());
        }
        let text = text.trim_start_matches('\u{feff}');
        let value: Value = serde_json::from_str(text).map_err(|e| format!("Invalid JSON: {e}"))?;
        let obj = value.as_object().ok_or("Profile must be a JSON object")?;
        if obj.contains_key("version") {
            // Deserialize the original JSON to reject duplicate versioned fields.
            let mut profile: Self =
                serde_json::from_str(text).map_err(|e| format!("Invalid profile: {e}"))?;
            profile.restore_k9_editor();
            profile.validate()?;
            return Ok((profile, Vec::new()));
        }
        let machine = match obj.get("machine") {
            Some(v) if v.is_object() => v,
            Some(_) => return Err("Legacy machine settings must be an object".into()),
            None => &value,
        };
        let pen = obj.get("pen");
        if pen.is_some_and(|v| !v.is_object()) {
            return Err("Legacy pen settings must be an object".into());
        }
        let name = obj
            .get("name")
            .or_else(|| machine.get("profile_name"))
            .and_then(Value::as_str)
            .unwrap_or("Legacy profile");
        let mut profile = if name.eq_ignore_ascii_case("k9") {
            Self {
                // Keep old profile migration defaults; only the explicit Rust K9 preset is faster.
                name: Self::K9_NAME.to_owned(),
                k9_start_gcode: Some(K9StartGcode::default()),
                ..Self::default()
            }
        } else {
            Self {
                name: name.to_owned(),
                ..Self::default()
            }
        };
        profile.bed_x = machine
            .get("bed_x")
            .and_then(Value::as_f64)
            .ok_or("Legacy bed_x is missing or invalid")?;
        profile.bed_y = machine
            .get("bed_y")
            .and_then(Value::as_f64)
            .ok_or("Legacy bed_y is missing or invalid")?;
        profile.origin = match machine.get("origin").and_then(Value::as_str) {
            None if machine.get("origin").is_none() => Origin::LeftBottom,
            Some("left_bottom") => Origin::LeftBottom,
            Some("center") => Origin::Center,
            _ => return Err("Unsupported legacy origin".into()),
        };
        if let Some(pen) = pen {
            for (key, output) in [
                ("offset_x", &mut profile.offset_x),
                ("offset_y", &mut profile.offset_y),
            ] {
                if let Some(v) = pen.get(key) {
                    *output = v
                        .as_f64()
                        .ok_or_else(|| format!("Invalid legacy pen {key}"))?;
                }
            }
        }
        profile.validate()?;
        let mut warnings = vec![
            "Legacy profile: imported bed size, origin, and XY offsets only. Re-measure Z and verify all limits and speeds before export.".to_owned()
        ];
        if obj.contains_key("gcode")
            || obj.contains_key("speed")
            || obj.contains_key("pen")
            || obj.contains_key("path")
            || obj.contains_key("fill")
        {
            warnings.push("Legacy templates, lift settings, feed rates, firmware overrides, placement and fill settings are not carried over.".into());
        }
        Ok((profile, warnings))
    }

    pub fn effective_area(&self) -> (f64, f64, f64, f64) {
        (
            0.0_f64.max(-self.offset_x),
            0.0_f64.max(-self.offset_y),
            self.bed_x.min(self.bed_x - self.offset_x),
            self.bed_y.min(self.bed_y - self.offset_y),
        )
    }

    /// P1S cutter exclusion in paper coordinates, accounting for the pen offset.
    /// This is a layout constraint, not a guarantee of clearance for a pen holder.
    pub fn excluded_paper_area(&self) -> Option<(f64, f64, f64, f64)> {
        (self.machine_preset == Some(MachinePreset::BambuP1s)).then_some((
            -self.offset_x,
            -self.offset_y,
            18.0 - self.offset_x,
            28.0 - self.offset_y,
        ))
    }

    fn check_excluded_segment(&self, a: Point, b: Point) -> Result<(), String> {
        let Some((x0, y0, x1, y1)) = self.excluded_paper_area() else {
            return Ok(());
        };
        if !hits_rect(a, b, (x0, y0, x1, y1)) {
            return Ok(());
        }
        Err("Path crosses the P1S excluded area (front-left 18 × 28 mm); move the artwork or adjust its order.".into())
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != SCHEMA {
            return Err(format!("Unsupported profile version {}", self.version));
        }
        if self.name.trim().is_empty()
            || self.name.chars().count() > 160
            || self.name.chars().any(char::is_control)
        {
            return Err("Profile name must have 1–160 printable characters".into());
        }
        for (label, value) in [
            ("bed width", self.bed_x),
            ("bed depth", self.bed_y),
            ("maximum Z", self.max_z),
        ] {
            if !(0.001..=10_000.0).contains(&value) {
                return Err(format!("Invalid {label}: specify 0.001–10000 mm"));
            }
        }
        if let Some(preset) = self.machine_preset {
            let nominal = preset.nominal_size_mm();
            if [self.bed_x, self.bed_y, self.max_z]
                .into_iter()
                .any(|dimension| dimension > nominal)
            {
                return Err(format!(
                    "Configured travel exceeds the nominal {nominal} mm size for {}",
                    preset.name()
                ));
            }
        }
        for (label, value, max) in [
            ("draw speed", self.draw_speed, 300.0),
            ("travel speed", self.travel_speed, 300.0),
            ("lift speed", self.pen_up_speed, 30.0),
            ("lowering speed", self.pen_down_speed, 30.0),
        ] {
            if !(0.001..=max).contains(&value) {
                return Err(format!("Invalid {label}: specify 0.001–{max} mm/s"));
            }
        }
        if self.touchdown_delay > 60_000 || self.liftup_delay > 60_000 {
            return Err("Pen delays must be between 0 and 60000 ms".into());
        }
        if self.machine_preset == Some(MachinePreset::VoxelabAries)
            && (self.touchdown_delay != 0 || self.liftup_delay != 0)
        {
            return Err(
                "Voxelab Aries does not emit unverified G4 dwell commands. Set both delays to 0."
                    .into(),
            );
        }
        if self.p1s_job.is_some() && self.machine_preset != Some(MachinePreset::BambuP1s) {
            return Err("P1S holder settings require the P1S preset".into());
        }
        if let Some(job) = &self.aries_job {
            job.validate(self)?;
        }
        if let Some(start) = &self.k9_start_gcode {
            if self.machine_preset.is_some() {
                return Err("K9 start G-code is not supported by this machine preset".into());
            }
            start.commands()?;
        }
        if let Some(lift) = self.k9_lift_mm {
            if self.machine_preset.is_some() || self.k9_start_gcode.is_none() {
                return Err("Relative lift requires the EasyThreed K9 profile".into());
            }
            if !(0.001..=self.max_z).contains(&lift) {
                return Err("K9 lift must be positive and within the Z limit".into());
            }
        }
        if !self.offset_x.is_finite() || !self.offset_y.is_finite() {
            return Err("XY offsets must be finite".into());
        }
        let (x0, y0, x1, y1) = self.effective_area();
        if x1 - x0 < 0.001 || y1 - y0 < 0.001 {
            return Err("XY offsets leave no usable drawing area".into());
        }
        if !(-10_000.0..=10_000.0).contains(&self.offset_z) {
            return Err("Z offset must be finite and within ±10000 mm".into());
        }
        if self.has_unmeasured_z() {
            return Ok(()); // Valid as a saved profile/layout; not as machine output.
        }
        let (up, down) = (self.clearance_z(), self.pen_down_z + self.offset_z);
        for z in [up, down] {
            if !(0.0..=self.max_z).contains(&z) || !(0.0..=self.max_z).contains(&rounded(z)) {
                return Err("Commanded Z heights, including offset and rounding, must be within the Z limits".into());
            }
        }
        if up <= down || rounded(up) <= rounded(down) {
            return Err("Pen-up Z must exceed pen-down Z at 0.001 mm command resolution".into());
        }
        Ok(())
    }

    /// Preflight XY placement without creating runnable machine code.
    pub fn check_layout(&self, strokes: &[Stroke]) -> Result<(), String> {
        self.validate()?;
        let mut remaining = MAX_POINTS;
        let mut previous = None;
        for (index, stroke) in strokes.iter().enumerate() {
            remaining = remaining
                .checked_sub(stroke.points.len().saturating_add(1))
                .ok_or("Layout exceeds the point limit")?;
            for (point_index, &point) in stroke.points.iter().enumerate() {
                self.command_point(point)
                    .map_err(|e| format!("Path {}, point {}: {e}", index + 1, point_index + 1))?;
                self.check_excluded_segment(previous.unwrap_or(point), point)
                    .map_err(|e| format!("Path {}: {e}", index + 1))?;
                previous = Some(point);
            }
            if stroke.closed
                && let (Some(last), Some(&first)) = (previous, stroke.points.first())
            {
                self.check_excluded_segment(last, first)?;
                previous = Some(first);
            }
        }
        Ok(())
    }

    fn paper_point(&self, point: Point) -> Point {
        let (cx, cy) = match self.origin {
            Origin::LeftBottom => (0.0, 0.0),
            Origin::Center => (self.bed_x / 2.0, self.bed_y / 2.0),
        };
        Point::new(point.x + cx - self.offset_x, point.y + cy - self.offset_y)
    }

    fn curve_point(&self, point: Point) -> Option<Point> {
        let paper = self.paper_point(point);
        let (x0, y0, x1, y1) = self.effective_area();
        // Do not clip a proposed bend at the limit; keep the straight link.
        if !(x0..=x1).contains(&paper.x) || !(y0..=y1).contains(&paper.y) {
            return None;
        }
        self.command_point(paper).ok()
    }

    fn command_point(&self, point: Point) -> Result<Point, String> {
        let (x0, y0, x1, y1) = self.effective_area();
        // Permit arithmetic noise at edges (e.g. rotating by 90 degrees), never
        // more than one millionth of the command resolution.
        const EPS: f64 = 1e-9;
        if !(x0 - EPS..=x1 + EPS).contains(&point.x) || !(y0 - EPS..=y1 + EPS).contains(&point.y) {
            return Err(format!(
                "({:.3}, {:.3}) mm is outside the effective drawing area",
                point.x, point.y
            ));
        }
        let (cx, cy) = match self.origin {
            Origin::LeftBottom => (0.0, 0.0),
            Origin::Center => (self.bed_x / 2.0, self.bed_y / 2.0),
        };
        let limits = (self.bed_x - cx, self.bed_y - cy);
        let x = (point.x.clamp(x0, x1) + self.offset_x - cx).clamp(-cx, limits.0);
        let y = (point.y.clamp(y0, y1) + self.offset_y - cy).clamp(-cy, limits.1);
        let command = Point::new(rounded(x), rounded(y));
        if !(-cx..=limits.0).contains(&command.x) || !(-cy..=limits.1).contains(&command.y) {
            return Err("An XY command would exceed the machine limits after rounding".into());
        }
        let paper_x = command.x + cx - self.offset_x;
        let paper_y = command.y + cy - self.offset_y;
        if !(-EPS..=self.bed_x + EPS).contains(&paper_x)
            || !(-EPS..=self.bed_y + EPS).contains(&paper_y)
        {
            return Err("The pen would exceed the bed after XY rounding".into());
        }
        Ok(command)
    }
}

#[derive(Debug)]
pub struct CurvedTravel {
    /// Index of the destination stroke in the planner's input.
    pub destination_stroke: usize,
    /// Rounded command points returned to the paper frame, including both endpoints.
    pub paper_points: Vec<Point>,
}

#[derive(Debug)]
pub struct Output {
    pub gcode: String,
    pub draw_mm: f64,
    /// Known XY travel, including both fitting-station legs on the P1S.
    pub travel_mm: f64,
    pub curved_travel: Vec<CurvedTravel>,
    /// Nominal movement and dwell only; excludes unknown initial XY/Z, acceleration,
    /// firmware overhead, and all manual or optional job homing/setup/parking.
    pub seconds: f64,
}

pub(crate) fn hits_rect(a: Point, b: Point, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> bool {
    // Slab intersection catches crossings even when both endpoints are outside.
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for (start, end, lo, hi) in [(a.x, b.x, x0, x1), (a.y, b.y, y0, y1)] {
        let delta = end - start;
        if delta == 0.0 {
            if start < lo || start > hi {
                return false;
            }
        } else {
            let t0 = (lo - start) / delta;
            let t1 = (hi - start) / delta;
            enter = enter.max(t0.min(t1));
            leave = leave.min(t0.max(t1));
            if enter > leave {
                return false;
            }
        }
    }
    true
}

fn rounded(value: f64) -> f64 {
    let v = (value * 1000.0).round() / 1000.0;
    if v == 0.0 { 0.0 } else { v }
}

fn xy_line(out: &mut String, point: Point, speed: f64) {
    writeln!(
        out,
        "G1 X{:.3} Y{:.3} F{:.3}",
        point.x,
        point.y,
        speed * 60.0
    )
    .expect("writing to String");
}

fn z_line(out: &mut String, height: f64, speed: f64) {
    writeln!(out, "G1 Z{height:.3} F{:.3}", speed * 60.0).expect("writing to String");
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Validates every coordinate before returning an export. Degenerate paths
/// after machine rounding are ignored; separate strokes are never joined.
/// Assumes the operator verified limits, manually homed, and cleared travel.
pub fn generate(strokes: &[Stroke], profile: &Profile) -> Result<Output, String> {
    generate_with_travel(strokes, profile, false)
}

/// Emits drawing G-code, optionally using bounded, checked quadratic
/// links in the pen-up phase. Drawing moves and all Z commands are unchanged.
pub fn generate_with_travel(
    strokes: &[Stroke],
    profile: &Profile,
    smooth_pen_up: bool,
) -> Result<Output, String> {
    profile.validate()?;
    if let Some(reason) = profile.export_blocker() {
        return Err(reason.into());
    }
    let p1s = profile.machine_preset == Some(MachinePreset::BambuP1s);
    if p1s {
        profile.check_layout(strokes)?;
    }
    let mut remaining = MAX_POINTS;
    let mut curve_budget = if smooth_pen_up {
        let baseline = strokes.iter().fold(0_usize, |sum, stroke| {
            sum.saturating_add(stroke.points.len().saturating_add(1))
        });
        MAX_POINTS
            .saturating_sub(baseline)
            .min(MAX_CURVE_EXTRA_POINTS)
    } else {
        0
    };
    let up = rounded(profile.clearance_z());
    let down = rounded(profile.pen_down_z + profile.offset_z);
    let mut result = Output {
        gcode: String::new(),
        draw_mm: 0.0,
        travel_mm: 0.0,
        curved_travel: Vec::new(),
        seconds: 0.0,
    };
    let mut lift_seconds = 0.0;
    result.gcode.push_str(if p1s {
        "; Penplot-Gcoder / P1S pen moves\n"
    } else if profile.aries_job.is_some() {
        "; Penplot-Gcoder / drawing moves\n"
    } else {
        "; Penplot-Gcoder / manual HOME before run\n"
    });
    if profile.machine_preset == Some(MachinePreset::VoxelabAries) {
        result.gcode.push_str(
            "; Voxelab Aries experimental: verify cold playback and absolute XYZ with pen removed\n",
        );
    }
    result.gcode.push_str(if profile.aries_job.is_some() {
        "G90\n"
    } else {
        "G21\nG90\n"
    });
    if let Some(start) = &profile.k9_start_gcode
        && start.enabled
    {
        result
            .gcode
            .push_str("; K9 experimental planner settings (not saved by this file)\n");
        result.gcode.push_str(&start.commands()?);
    }

    let station = profile.p1s_job.as_ref().filter(|_| p1s);
    let first_z_speed = if station.is_some_and(|j| j.fitting_z() > up) {
        profile.pen_down_speed
    } else {
        profile.pen_up_speed
    };
    z_line(&mut result.gcode, up, first_z_speed);
    let mut last_end: Option<[Point; 2]> = None;
    let mut current_ink = None;
    for (index, stroke) in strokes.iter().enumerate() {
        remaining = remaining
            .checked_sub(stroke.points.len().saturating_add(1))
            .ok_or("Export exceeds the point limit")?;
        let mut points = Vec::with_capacity(stroke.points.len());
        for (point_index, &point) in stroke.points.iter().enumerate() {
            let command = profile
                .command_point(point)
                .map_err(|e| format!("Path {}, point {}: {e}", index + 1, point_index + 1))?;
            if points
                .last()
                .copied()
                .is_some_and(|last| distance(last, command) == 0.0)
            {
                continue;
            }
            points.push(command);
        }
        if points.len() < 2 {
            continue;
        }
        let ink = crate::ink_rgb(&stroke.layer);
        if ink != current_ink {
            let rgb = ink.unwrap_or([0, 0, 0]);
            writeln!(
                result.gcode,
                "; INK #{:02X}{:02X}{:02X}",
                rgb[0], rgb[1], rgb[2]
            )
            .expect("writing to String");
            current_ink = ink;
        }
        let first = points[0];
        if stroke.closed && distance(first, *points.last().expect("nonempty")) != 0.0 {
            points.push(first);
        }

        if let Some(prior) = last_end {
            let mut previous = prior[1];
            if let Some(vertices) =
                crate::travel_curve::between(prior, [first, points[1]], curve_budget, |p| {
                    profile.curve_point(p)
                })
            {
                curve_budget -= vertices.len();
                let paper_points = std::iter::once(previous)
                    .chain(vertices.iter().copied())
                    .chain(std::iter::once(first))
                    .map(|p| profile.paper_point(p))
                    .collect();
                result.curved_travel.push(CurvedTravel {
                    destination_stroke: index,
                    paper_points,
                });
                for vertex in vertices {
                    result.travel_mm += distance(previous, vertex);
                    xy_line(&mut result.gcode, vertex, profile.travel_speed);
                    previous = vertex;
                }
            }
            result.travel_mm += distance(previous, first);
        } else if let Some(j) = station {
            result.travel_mm += distance(j.station(), first);
        }
        xy_line(&mut result.gcode, first, profile.travel_speed);
        z_line(&mut result.gcode, down, profile.pen_down_speed);
        if profile.touchdown_delay != 0 {
            writeln!(result.gcode, "G4 P{}", profile.touchdown_delay).expect("writing to String");
        }
        for segment in points.windows(2) {
            result.draw_mm += distance(segment[0], segment[1]);
            xy_line(&mut result.gcode, segment[1], profile.draw_speed);
        }
        if profile.liftup_delay != 0 {
            writeln!(result.gcode, "G4 P{}", profile.liftup_delay).expect("writing to String");
        }
        z_line(&mut result.gcode, up, profile.pen_up_speed);
        let dwell = f64::from(profile.touchdown_delay + profile.liftup_delay) / 1000.0;
        result.seconds += dwell;
        lift_seconds += (up - down) / profile.pen_up_speed + (up - down) / profile.pen_down_speed;
        last_end = Some([points[points.len() - 2], points[points.len() - 1]]);
    }
    let last = last_end.ok_or("No drawable strokes at command resolution")?;
    if let Some(j) = station {
        result.travel_mm += distance(last[1], j.station());
        let fitting_lift = j.fitting_z() - up;
        lift_seconds += fitting_lift / profile.pen_down_speed + fitting_lift / profile.pen_up_speed;
    }
    result.seconds += result.draw_mm / profile.draw_speed + result.travel_mm / profile.travel_speed;
    result.seconds += lift_seconds;
    if p1s {
        result.gcode = crate::p1s::wrap(&result.gcode, profile)?;
    } else if profile.aries_job.is_some() {
        result.gcode = crate::aries::wrap(&result.gcode, profile)?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(coords: &[(f64, f64)], closed: bool) -> Stroke {
        Stroke {
            points: coords.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            closed,
            layer: "Example".into(),
            group: 0,
            filled: false,
        }
    }

    #[test]
    fn curved_links_add_only_up_moves_and_preserve_drawing() {
        let profile = Profile {
            touchdown_delay: 23,
            liftup_delay: 31,
            ..Profile::k9()
        };
        let paths = [
            stroke(&[(5., 5.), (10., 10.)], false),
            stroke(&[(30., 10.), (35., 5.)], false),
        ];
        let straight = generate(&paths, &profile).unwrap();
        let off = generate_with_travel(&paths, &profile, false).unwrap();
        let curve = generate_with_travel(&paths, &profile, true).unwrap();
        assert_eq!(straight.gcode, off.gcode);
        assert!(straight.curved_travel.is_empty());
        assert_eq!(curve.curved_travel.len(), 1);
        let link = &curve.curved_travel[0];
        assert_eq!(link.destination_stroke, 1);
        assert_eq!(link.paper_points.first(), Some(&Point::new(10., 10.)));
        assert_eq!(link.paper_points.last(), Some(&Point::new(30., 10.)));
        assert!(link.paper_points[1].y > 10.);
        assert!(link.paper_points.iter().all(|p| p.y <= 10.751));
        assert!(
            link.paper_points
                .windows(2)
                .all(|pair| pair[1].x > pair[0].x)
        );
        let travel: f64 = link
            .paper_points
            .windows(2)
            .map(|p| p[0].distance(p[1]))
            .sum();
        assert!((curve.travel_mm - travel).abs() < 1e-10);
        assert!(curve.travel_mm > straight.travel_mm);
        assert_eq!(curve.draw_mm, straight.draw_mm);
        assert!(
            (curve.seconds
                - straight.seconds
                - (curve.travel_mm - straight.travel_mm) / profile.travel_speed)
                .abs()
                < 1e-10
        );

        fn split(gcode: &str) -> (Vec<&str>, Vec<&str>) {
            gcode.lines().partition(|line| line.starts_with("G1 X"))
        }
        let (straight_xy, straight_other) = split(&straight.gcode);
        let (curve_xy, curve_other) = split(&curve.gcode);
        assert_eq!(straight_other, curve_other);
        assert_eq!(&curve_xy[..2], &straight_xy[..2]);
        assert_eq!(
            &curve_xy[curve_xy.len() - 2..],
            &straight_xy[straight_xy.len() - 2..]
        );
        let up = curve
            .gcode
            .split("G4 P31\nG1 Z4.000 F120.000\n")
            .nth(1)
            .unwrap()
            .split("G1 Z2.000 ")
            .next()
            .unwrap();
        assert_eq!(up.lines().count(), link.paper_points.len() - 1);
        assert!(
            up.lines()
                .all(|line| line.starts_with("G1 X") && line.ends_with(" F2400.000"))
        );
    }

    #[test]
    fn straight_short_and_out_of_bounds_controls_fall_back() {
        let profile = Profile {
            origin: Origin::Center,
            offset_y: 1.0,
            ..Profile::default()
        };
        let examples = [
            [
                stroke(&[(5., 10.), (10., 10.)], false),
                stroke(&[(30., 10.), (35., 10.)], false),
            ],
            [
                stroke(&[(5., 5.), (10., 10.)], false),
                stroke(&[(11., 10.), (15., 5.)], false),
            ],
            [
                stroke(&[(5., 94.), (10., 99.)], false),
                stroke(&[(30., 99.), (35., 94.)], false),
            ],
        ];
        for paths in examples {
            let direct = generate(&paths, &profile).unwrap();
            let quadratic = generate_with_travel(&paths, &profile, true).unwrap();
            assert!(quadratic.curved_travel.is_empty());
            assert_eq!(direct.gcode, quadratic.gcode);
        }
    }

    #[test]
    fn native_prior_k9_profiles_gain_the_off_editor_without_changing_output() {
        let mut json = serde_json::to_value(Profile::k9()).unwrap();
        json.as_object_mut().unwrap().remove("k9_start_gcode");
        json.as_object_mut().unwrap().remove("k9_lift_mm");
        json["travel_speed"] = 36.0.into();
        json["pen_up_z"] = 7.15.into();
        let old: Profile = serde_json::from_value(json.clone()).unwrap();
        let (new, _) = Profile::from_json(&json.to_string()).unwrap();
        assert_eq!(new.k9_start_gcode, Some(K9StartGcode::default()));
        assert_eq!(new.travel_speed, 36.0);
        assert_eq!(new.pen_up_z, 7.15);
        let art = [stroke(&[(1.0, 2.0), (3.0, 2.0)], false)];
        assert_eq!(
            generate(&art, &new).unwrap().gcode,
            generate(&art, &old).unwrap().gcode
        );
        for preset in [MachinePreset::BambuP1s, MachinePreset::VoxelabAries] {
            let mut foreign = Profile::for_machine(preset);
            assert!(foreign.k9_start_gcode.is_none());
            foreign.k9_start_gcode = Some(K9StartGcode {
                enabled: true,
                ..Default::default()
            });
            assert!(generate(&art, &foreign).is_err());
        }
    }

    #[test]
    fn disjoint_paths_and_eof_are_lifted_and_output_is_reproducible() {
        let profile = Profile {
            offset_x: 1.0,
            offset_y: -1.0,
            offset_z: 0.5,
            touchdown_delay: 20,
            liftup_delay: 25,
            ..Profile::default()
        };
        let paths = [
            stroke(&[(0.0, 1.0), (3.0, 1.0)], false),
            stroke(&[(7.0, 1.0), (7.0, 7.0)], false),
        ];
        let output = generate(&paths, &profile).unwrap();
        assert_eq!(
            output.gcode,
            concat!(
                "; Penplot-Gcoder / manual HOME before run\n",
                "G21\nG90\n",
                "G1 Z5.500 F120.000\n",
                "G1 X1.000 Y0.000 F1200.000\n",
                "G1 Z2.500 F120.000\n",
                "G4 P20\n",
                "G1 X4.000 Y0.000 F600.000\n",
                "G4 P25\n",
                "G1 Z5.500 F120.000\n",
                "G1 X8.000 Y0.000 F1200.000\n",
                "G1 Z2.500 F120.000\n",
                "G4 P20\n",
                "G1 X8.000 Y6.000 F600.000\n",
                "G4 P25\n",
                "G1 Z5.500 F120.000\n",
            )
        );
        assert_eq!(output.draw_mm, 9.0);
        assert_eq!(output.travel_mm, 4.0);
        assert!((output.seconds - 7.19).abs() < 1e-8);
        assert_eq!(output.gcode, generate(&paths, &profile).unwrap().gcode);
    }

    #[test]
    fn drawing_lowers_the_pen_and_finishes_at_clearance() {
        let profile = Profile::default();
        let paths = [stroke(&[(1.0, 4.0), (3.0, 4.0)], false)];
        let out = generate(&paths, &profile).unwrap();
        let z: Vec<_> = out
            .gcode
            .lines()
            .filter(|l| l.starts_with("G1 Z"))
            .collect();
        assert_eq!(
            z,
            [
                "G1 Z5.000 F120.000",
                "G1 Z2.000 F120.000",
                "G1 Z5.000 F120.000"
            ]
        );
        assert!((out.seconds - 3.2).abs() < 1e-8);
        assert!(generate(&[], &profile).is_err());
    }

    #[test]
    fn invalid_art_or_offsets_are_blocked_even_if_only_one_is_out_of_bounds() {
        let profile = Profile {
            offset_x: 10.0,
            offset_y: -10.0,
            ..Profile::default()
        };
        assert_eq!(profile.effective_area(), (0.0, 10.0, 90.0, 100.0));
        let generate_for = |start| generate(&[stroke(&[start, (50.0, 50.0)], false)], &profile);
        assert!(generate_for((-1.0, 55.0)).is_err()); // paper only
        assert!(generate_for((91.0, 55.0)).is_err()); // machine only
        assert!(generate_for((45.0, 9.99)).is_err());
        assert!(generate_for((45.0, 101.0)).is_err());
        assert!(generate_for((f64::NAN, 45.0)).is_err());
        assert!(generate_for((0.0, 100.0)).is_ok());
        assert!(generate_for((90.0, 10.0)).is_ok());
    }

    #[test]
    fn center_origin_is_applied_only_to_machine_commands() {
        let profile = Profile {
            origin: Origin::Center,
            offset_x: 10.0,
            ..Profile::default()
        };
        let output = generate(&[stroke(&[(0.0, 0.0), (90.0, 100.0)], false)], &profile).unwrap();
        assert!(output.gcode.contains("G1 X-40.000 Y-50.000 F1200.000"));
        assert!(output.gcode.contains("G1 X50.000 Y50.000 F600.000"));
        assert_eq!(profile.effective_area(), (0.0, 0.0, 90.0, 100.0));
    }

    #[test]
    fn rounded_commands_cannot_exceed_configured_machine_limits() {
        let profile = Profile {
            bed_x: 56.9999,
            ..Profile::default()
        };
        let paths = [stroke(&[(0.0, 0.0), (56.9999, 5.0)], false)];
        assert!(
            generate(&paths, &profile)
                .unwrap_err()
                .contains("after rounding")
        );
        let rounding_with_offset = Profile {
            offset_x: 0.0004,
            ..Profile::default()
        };
        assert!(
            generate(&paths, &rounding_with_offset)
                .unwrap_err()
                .contains("pen would exceed the bed")
        );
        let too_high = Profile {
            max_z: 4.9999,
            pen_up_z: 4.9999,
            ..Profile::default()
        };
        assert!(too_high.validate().is_err());
        let collapsed = Profile {
            pen_up_z: 2.0001,
            ..Profile::default()
        };
        assert!(collapsed.validate().is_err());
        let unsafe_z = Profile {
            offset_z: -2.1,
            ..Profile::default()
        };
        assert!(unsafe_z.validate().is_err());
    }

    #[test]
    fn closure_works_with_or_without_an_explicit_duplicate() {
        let profile = Profile::default();
        let a = generate(
            &[stroke(&[(10.0, 10.0), (20.0, 10.0), (20.0, 20.0)], true)],
            &profile,
        )
        .unwrap();
        let b = generate(
            &[stroke(
                &[(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 10.0)],
                true,
            )],
            &profile,
        )
        .unwrap();
        assert_eq!(a.gcode, b.gcode);
        assert!(a.gcode.contains("G1 X10.000 Y10.000 F600.000\nG1 Z"));
    }

    #[test]
    fn degenerate_or_outside_single_point_is_not_emitted() {
        let profile = Profile::default();
        let collapsed = stroke(&[(0.0, 0.0), (0.0001, 0.0002)], false);
        assert!(
            generate(&[collapsed], &profile)
                .unwrap_err()
                .contains("No drawable")
        );
        let outside = stroke(&[(101.0, 101.0)], false);
        assert!(
            generate(&[outside], &profile)
                .unwrap_err()
                .contains("drawing area")
        );
        assert!(generate(&[], &profile).is_err());
    }

    #[test]
    fn nominal_plot_time_includes_xy_z_and_dwell() {
        let profile = Profile {
            touchdown_delay: 100,
            liftup_delay: 200,
            ..Profile::default()
        };
        let strokes = [
            stroke(&[(10.0, 10.0), (20.0, 10.0)], false),
            stroke(&[(24.0, 10.0), (34.0, 10.0)], false),
        ];
        let plot = generate(&strokes, &profile).unwrap();
        assert!((plot.seconds - 8.8).abs() < 1e-8);
    }

    #[test]
    fn only_the_explicit_rust_k9_preset_uses_forty_mm_per_second_for_travel() {
        let default = Profile::default();
        let k9 = Profile::k9();
        assert_eq!(k9.travel_speed, 40.0);
        assert_eq!(k9.draw_speed, 30.0);
        assert_eq!(k9.pen_up_speed, default.pen_up_speed);
        assert_eq!(k9.pen_down_speed, default.pen_up_speed * 0.5);
        let (legacy, _) = Profile::from_json(include_str!("../profiles/printers/K9.json")).unwrap();
        assert_eq!(legacy.travel_speed, default.travel_speed);
        let (native, _) = Profile::from_json(&serde_json::to_string(&default).unwrap()).unwrap();
        assert_eq!(native.travel_speed, default.travel_speed);
        let output = generate(&[stroke(&[(10.0, 10.0), (20.0, 10.0)], false)], &k9).unwrap();
        assert!(output.gcode.contains("G1 X10.000 Y10.000 F2400.000"));
        assert!(output.gcode.contains("G1 X20.000 Y10.000 F1800.000"));
    }

    #[test]
    fn migration_for_all_bundled_profiles_and_native_roundtrip() {
        for (raw, (x, y)) in [
            (include_str!("../profiles/printers/K9.json"), (100.0, 100.0)),
            (
                include_str!("../profiles/printers/Ender-3.json"),
                (220.0, 220.0),
            ),
            (
                include_str!("../profiles/printers/Prusa-MK3.json"),
                (250.0, 210.0),
            ),
            (
                include_str!("../profiles/printers/Creality-CR10.json"),
                (300.0, 300.0),
            ),
        ] {
            let (profile, warnings) = Profile::from_json(raw).unwrap();
            assert!(!warnings.is_empty());
            assert_eq!((profile.bed_x, profile.bed_y), (x, y));
            assert_eq!(profile.draw_speed, Profile::default().draw_speed);
            assert_eq!(profile.pen_up_z, Profile::default().pen_up_z);
            let (restored, warnings) =
                Profile::from_json(&serde_json::to_string(&profile).unwrap()).unwrap();
            assert_eq!(profile, restored);
            assert!(warnings.is_empty());
        }
    }

    #[test]
    fn legacy_raw_commands_do_not_reach_the_output() {
        let raw = r#"{"machine":{"bed_x":100,"bed_y":95,"origin":"center"},
            "pen":{"offset_x":3.5,"offset_y":-2.5,"pen_down_z":199},
            "gcode":{"start_code":"G28\nM104 S260","end_code":"M84","pen_up_code":"M280 P0 S180"}}"#;
        let (profile, warnings) = Profile::from_json(raw).unwrap();
        assert_eq!(profile.origin, Origin::Center);
        assert_eq!((profile.offset_x, profile.offset_y), (3.5, -2.5));
        assert_eq!(warnings.len(), 2);
        let output = generate(&[stroke(&[(10.0, 10.0), (11.0, 11.0)], false)], &profile).unwrap();
        for l in output.gcode.lines().filter(|l| !l.starts_with(';')) {
            assert!(matches!(
                l.split_ascii_whitespace().next().unwrap(),
                "G1" | "G21" | "G90" | "G4"
            ));
        }
    }

    #[test]
    fn malformed_profiles_and_bad_parameters_fail_explicitly() {
        for raw in [
            "",
            "[]",
            "{}",
            r#"{"bed_x": 100, "bed_y": 100, "origin": null}"#,
            r#"{"bed_x": 100, "bed_y": "100"}"#,
            r#"{"version": 2, "bed_x": 100, "bed_y": 100}"#,
        ] {
            assert!(Profile::from_json(raw).is_err(), "accepted {raw}");
        }
        for profile in [
            Profile {
                draw_speed: f64::NAN,
                ..Profile::default()
            },
            Profile {
                pen_down_speed: 0.0,
                ..Profile::default()
            },
            Profile {
                touchdown_delay: 60_001,
                ..Profile::default()
            },
            Profile {
                offset_x: 100.0,
                ..Profile::default()
            },
            Profile {
                bed_x: f64::INFINITY,
                ..Profile::default()
            },
        ] {
            assert!(profile.validate().is_err(), "{profile:?}");
        }
    }
}
