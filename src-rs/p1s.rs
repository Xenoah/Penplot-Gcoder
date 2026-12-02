//! Fixed P1S, 0.4 mm nozzle, removable holder, 10 mm setting gauge.
//! The host never sends a job. Homing and indefinite operator pauses are untimed.
use crate::{MachinePreset, Origin, Point, Profile};
use serde::{Deserialize, Serialize};
use std::ops::Range;

const BEGIN: &str = "; PENPLOT P1S ROUTE BEGIN\n";
const END: &str = "; PENPLOT P1S ROUTE END\n";
pub(crate) const CORE_HEADER: &str = "; Penplot-Gcoder / P1S pen moves\nG21\nG90\n";
const BED: f64 = 256.;
const GAUGE: f64 = 10.;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct P1sJob {
    /// All measurements apply to the same paper, fixed nozzle, and repeatable holder.
    pub measured: bool,
    /// Operator verified bare-head homing and indefinite manual pauses on their own configuration.
    pub setup_verified: bool,
    /// Absolute nozzle Z when the uncompressed pen first touches the paper.
    pub contact_z: f64,
    /// Nozzle position for fitting/removal, in machine XY.
    pub station_x: f64,
    pub station_y: f64,
    /// Distances from nozzle to holder extremes, including pen, clips and clearance.
    pub left: f64,
    pub right: f64,
    pub front: f64,
    pub back: f64,
}

pub const NEED_MEASUREMENTS: &str = "P1S layout-only: measure the removable holder, fitting station, contact and clearance Z, then confirm the P1S setup.";
pub const NEED_SETUP_CHECK: &str = "P1S layout-only: verify bare-head homing, manual pauses and holder clearance on this firmware and mount.";
pub const INVALID_SETUP: &str = "P1S: check the 256 mm front-left bed, Z limits, tip offset, holder envelope and 10 mm gauge heights.";
fn rounded(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}

impl P1sJob {
    pub fn fitting_z(&self) -> f64 {
        rounded(self.contact_z + GAUGE)
    }
    pub fn station(&self) -> Point {
        Point::new(rounded(self.station_x), rounded(self.station_y))
    }
    pub(crate) fn valid_measurements(&self, p: &Profile) -> bool {
        let down = rounded(p.pen_down_z + p.offset_z);
        let up = rounded(p.clearance_z());
        p.machine_preset == Some(MachinePreset::BambuP1s)
            && p.origin == Origin::LeftBottom
            && p.bed_x == BED
            && p.bed_y == BED
            && (0.001..=250.).contains(&p.max_z)
            && self.contact_z.is_finite()
            && down >= 0.5
            && (0.0..=1.).contains(&(self.contact_z - down))
            && up >= self.contact_z + 1.
            && self.fitting_z() >= up
            && self.fitting_z() <= p.max_z
            && [p.pen_up_speed, p.pen_down_speed]
                .iter()
                .all(|s| (0.001..=20.).contains(s))
            && [self.left, self.right, self.front, self.back]
                .iter()
                .all(|v| (0.0..BED).contains(v))
            && self.left + self.right > 0.
            && self.front + self.back > 0.
            && (-self.left..=self.right).contains(&-p.offset_x)
            && (-self.front..=self.back).contains(&-p.offset_y)
            && self.check_segment(self.station(), self.station()).is_ok()
    }
    fn check_segment(&self, a: Point, b: Point) -> Result<(), String> {
        for p in [a, b] {
            if !(self.left..=BED - self.right).contains(&p.x)
                || !(self.front..=BED - self.back).contains(&p.y)
            {
                return Err("P1S holder or pen would leave the measured bed envelope".into());
            }
        }
        // Minkowski sum of the cutter rectangle with the reflected holder footprint.
        if crate::machine::hits_rect(
            a,
            b,
            (-self.right, -self.back, 18. + self.left, 28. + self.front),
        ) {
            return Err("P1S holder or pen crosses the front-left excluded area".into());
        }
        Ok(())
    }
    fn header(&self, p: &Profile) -> String {
        let s = self.station();
        format!(
            concat!(
                "; HEADER_BLOCK_START\n",
                "; BambuStudio compatible P1S pen job / Penplot-Gcoder\n",
                "; total layer number: 2\n",
                "; total filament length [mm] : 0.00\n",
                "; HEADER_BLOCK_END\n",
                "; EXECUTABLE_BLOCK_START\n",
                "; Start with bare toolhead; fit holder only at the first operator pause\n",
                "G21\n",
                "G90\n",
                "M104 S0\n",
                "M140 S0\n",
                "M73 P0\n",
                "G28\n",
                "M104 S0\n",
                "M140 S0\n",
                "M1002 gcode_claim_action : 0\n",
                "; MACHINE_START_GCODE_END\n",
                "G1 Z{:.3} F{:.3}\n",
                "G1 X{:.3} Y{:.3} F{:.3}\n",
                "; Fit holder, set tip on 10 mm gauge on paper, remove gauge, then resume\n",
                "; layer num/total_layer_count: 1/2\n",
                "M73 L1\n",
                "M991 S0 P0\n",
                "M400\n",
                "M400 U1\n",
                "M104 S0\n",
                "M140 S0\n",
                "{}",
            ),
            self.fitting_z(),
            p.pen_up_speed * 60.,
            s.x,
            s.y,
            p.travel_speed * 60.,
            BEGIN
        )
    }
    fn return_moves(&self, p: &Profile) -> String {
        let s = self.station();
        format!(
            "G1 Z{:.3} F{:.3}\nG1 X{:.3} Y{:.3} F{:.3}\n",
            self.fitting_z(),
            p.pen_up_speed * 60.,
            s.x,
            s.y,
            p.travel_speed * 60.
        )
    }
}
const FOOTER: &str = concat!(
    "; PENPLOT P1S ROUTE END\n",
    "; Remove pen and holder at the station, then resume to finish\n",
    "M104 S0\n",
    "M140 S0\n",
    "; layer num/total_layer_count: 2/2\n",
    "M73 L2\n",
    "M991 S0 P1\n",
    "M400\n",
    "M400 U1\n",
    "M104 S0\n",
    "M140 S0\n",
    "M73 P100 R0\n",
    "M400\n",
    "; EXECUTABLE_BLOCK_END\n",
);

fn setup(p: &Profile) -> Result<&P1sJob, String> {
    let j = p
        .p1s_job
        .as_ref()
        .filter(|j| j.measured)
        .ok_or(NEED_MEASUREMENTS)?;
    if !j.valid_measurements(p) {
        return Err(INVALID_SETUP.into());
    }
    if !j.setup_verified {
        return Err(NEED_SETUP_CHECK.into());
    }
    Ok(j)
}

fn number(word: Option<&str>, key: char) -> Result<f64, String> {
    word.and_then(|s| s.strip_prefix(key))
        .filter(|s| {
            let unsigned = s.strip_prefix('-').unwrap_or(s);
            unsigned.split_once('.').is_some_and(|(whole, frac)| {
                !whole.is_empty()
                    && frac.len() == 3
                    && whole
                        .bytes()
                        .chain(frac.bytes())
                        .all(|b| b.is_ascii_digit())
            })
        })
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite() && rounded(*v) == *v)
        .ok_or_else(|| format!("Invalid P1S plot parameter {key}"))
}

/// Inspect the actual rounded output, including each subdivision of a curved travel.
/// Callback receives ink segments in paper coordinates for the plate thumbnail.
fn inspect_core(
    core: &str,
    p: &Profile,
    j: &P1sJob,
    mut ink: impl FnMut(Point, Point),
) -> Result<(), String> {
    if core.bytes().any(|b| b != b'\n' && !(32..=126).contains(&b)) {
        return Err("Invalid control byte in P1S plot".into());
    }
    let body = core
        .strip_prefix(CORE_HEADER)
        .ok_or("Invalid P1S plot header")?;
    let (up, down) = (rounded(p.clearance_z()), rounded(p.pen_down_z + p.offset_z));
    let mut xy = j.station();
    let mut z = j.fitting_z();
    let (mut positioned, mut drew) = (false, false);
    for line in body.lines() {
        if let Some(color) = line.strip_prefix("; INK #")
            && color.len() == 6
            && color.bytes().all(|b| b.is_ascii_hexdigit())
        {
            continue;
        }
        let mut words = line.split_ascii_whitespace();
        let op = words.next();
        let axis = words.next();
        match (op, axis) {
            (Some("G1"), Some(w)) if w.starts_with('Z') => {
                let next = number(Some(w), 'Z')?;
                if next != up && !(next == down && positioned) {
                    return Err("Unexpected P1S pen Z target".into());
                }
                let feed = number(words.next(), 'F')?;
                let expected = if next < z {
                    p.pen_down_speed
                } else {
                    p.pen_up_speed
                };
                if feed <= 0. || (feed - expected * 60.).abs() > 0.000_500_000_01 {
                    return Err("Unexpected P1S Z feed".into());
                }
                z = next;
            }
            (Some("G1"), Some(w)) if w.starts_with('X') => {
                let next = Point::new(number(Some(w), 'X')?, number(words.next(), 'Y')?);
                let feed = number(words.next(), 'F')?;
                let drawing = z == down;
                let expected = if drawing {
                    p.draw_speed
                } else {
                    p.travel_speed
                };
                if !(z == up || (drawing && positioned))
                    || feed <= 0.
                    || (feed - expected * 60.).abs() > 0.000_500_000_01
                {
                    return Err("Unexpected P1S XY feed or height".into());
                }
                j.check_segment(xy, next)?;
                if drawing {
                    ink(
                        Point::new(xy.x - p.offset_x, xy.y - p.offset_y),
                        Point::new(next.x - p.offset_x, next.y - p.offset_y),
                    );
                    drew = true;
                }
                positioned = true;
                xy = next;
            }
            (Some("G4"), Some(w))
                if w.strip_prefix('P')
                    .and_then(|s| s.parse::<u32>().ok())
                    .is_some_and(|v| v <= 60_000) => {}
            _ => return Err("Unsupported P1S plot command".into()),
        }
        if words.next().is_some() {
            return Err("Unexpected P1S plot parameter".into());
        }
    }
    if !drew || z != up {
        return Err("P1S plot must draw and finish at clearance".into());
    }
    j.check_segment(xy, j.station())
}

pub(crate) fn wrap(core: &str, p: &Profile) -> Result<String, String> {
    let j = setup(p)?;
    inspect_core(core, p, j, |_, _| {})?;
    Ok(format!(
        "{}{core}{}{FOOTER}",
        j.header(p),
        j.return_moves(p)
    ))
}

pub(crate) fn inspect(
    source: &str,
    p: &Profile,
    ink: impl FnMut(Point, Point),
) -> Result<Range<usize>, String> {
    let j = setup(p)?;
    let header = j.header(p);
    let route = source
        .strip_prefix(&header)
        .and_then(|s| s.strip_suffix(FOOTER))
        .ok_or("P1S job wrapper differs from measured setup")?;
    let core = route
        .strip_suffix(&j.return_moves(p))
        .ok_or("P1S return-to-station moves differ from setup")?;
    inspect_core(core, p, j, ink)?;
    debug_assert!(source[header.len() + route.len()..].starts_with(END));
    Ok(header.len()..header.len() + route.len())
}
