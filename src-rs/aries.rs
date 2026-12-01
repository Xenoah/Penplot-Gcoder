//! A fixed, cold FlashPrint-style job wrapper derived from an operator-provided
//! VoxelMaker sample. Never copies arbitrary template text or print geometry.
use crate::{MachinePreset, Origin, Profile};
use serde::{Deserialize, Serialize};
use std::{fmt::Write as _, ops::Range};

const BEGIN: &str = "; PENPLOT ARIES PLOT BEGIN\n";
const END: &str = "; PENPLOT ARIES PLOT END\n";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AriesJob {
    pub home_before_run: bool,
    pub park_after_run: bool,
    /// Intermediate clearance used before XY homing, not the paper contact Z.
    pub home_clearance_z: f64,
}
impl Default for AriesJob {
    fn default() -> Self {
        Self {
            home_before_run: false,
            park_after_run: false,
            home_clearance_z: 50.0,
        }
    }
}
impl AriesJob {
    pub(crate) fn validate(&self, profile: &Profile) -> Result<(), String> {
        if profile.machine_preset != Some(MachinePreset::VoxelabAries) {
            return Err("FlashPrint cold jobs require the Voxelab Aries preset".into());
        }
        if profile.origin != Origin::Center {
            return Err("FlashPrint cold jobs require center XY origin".into());
        }
        if !(0.0..=10_000.0).contains(&self.home_clearance_z)
            || (self.home_before_run && self.home_clearance_z > profile.max_z)
        {
            return Err("Aries home clearance must be within Maximum Z".into());
        }
        if self.home_before_run && self.home_clearance_z < profile.clearance_z() {
            return Err("Aries home clearance must be at least the calibrated Clearance Z".into());
        }
        Ok(())
    }
}

/// Envelope of actual rounded plot/travel coordinates, including smoothed travel.
fn envelope(body: &str) -> Result<[f64; 5], String> {
    let mut bounds = [
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0_f64,
    ];
    for line in body.lines().filter(|line| line.starts_with("G1 ")) {
        for token in line.split_ascii_whitespace().skip(1) {
            let Some(value) = token
                .get(1..)
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite())
            else {
                return Err("Invalid generated Aries move".into());
            };
            match token.as_bytes()[0] {
                b'X' => {
                    bounds[0] = bounds[0].min(value);
                    bounds[1] = bounds[1].max(value);
                }
                b'Y' => {
                    bounds[2] = bounds[2].min(value);
                    bounds[3] = bounds[3].max(value);
                }
                b'Z' => bounds[4] = bounds[4].max(value),
                b'F' => {}
                _ => return Err("Unexpected parameter in Aries plot body".into()),
            }
        }
    }
    if bounds.iter().any(|v| !v.is_finite()) {
        return Err("Aries plot needs XY coordinates".into());
    }
    Ok(bounds)
}

pub(crate) fn wrap(body: &str, profile: &Profile) -> Result<String, String> {
    let job = profile
        .aries_job
        .as_ref()
        .ok_or("Missing Aries cold-job settings")?;
    job.validate(profile)?;
    let [min_x, max_x, min_y, max_y, mut max_z] = envelope(body)?;
    if job.home_before_run {
        max_z = max_z.max(job.home_clearance_z);
    }
    let mut out = String::from("; Penplot-Gcoder / Voxelab Aries cold pen job\n");
    out.push_str(if job.home_before_run {
        "; File includes homing; verify mount clearance before running\n"
    } else {
        "; Manual HOME and stored offsets must be established before running\n"
    });
    // M603 is the envelope declaration observed in the supplied VoxelMaker file.
    // It remains an experimental dialect, not a generic Marlin command.
    writeln!(
        out,
        "M603 MINX{min_x:.3} MAXX{max_x:.3} MINY{min_y:.3} MAXY{max_y:.3} Z{max_z:.3} T0"
    )
    .unwrap();
    out.push_str("M104 S0 T0\nM140 S0 T0\nM107\nG90\n");
    if job.home_before_run {
        out.push_str("G28\nM132 X Y Z A B\n");
        writeln!(
            out,
            "G1 Z{:.3} F{:.3}",
            job.home_clearance_z,
            profile.pen_up_speed.min(7.0) * 60.0
        )
        .unwrap();
        writeln!(
            out,
            "G161 X Y F{:.3}",
            profile.travel_speed.min(55.0) * 60.0
        )
        .unwrap();
    }
    out.push_str("M108 T0\n");
    out.push_str(BEGIN);
    out.push_str(body);
    out.push_str(END);
    out.push_str("M104 S0 T0\nM140 S0 T0\n");
    if job.park_after_run {
        writeln!(out, "G162 Z F{:.3}", profile.pen_up_speed.min(30.0) * 60.0).unwrap();
        out.push_str("G28 X Y\nM132 X Y A B\n");
    }
    // Keep motors holding at the final clearance. No M18, G91, heating wait,
    // extrusion, purge, or unknown M651/M652 fan functions are copied.
    Ok(out)
}

pub(crate) fn plot_range(gcode: &str, profile: &Profile) -> Result<Range<usize>, String> {
    let begin = gcode.find(BEGIN).ok_or("Missing Aries plot begin")? + BEGIN.len();
    let end = gcode[begin..].find(END).ok_or("Missing Aries plot end")? + begin;
    if wrap(&gcode[begin..end], profile)? != gcode {
        return Err("Aries job wrapper differs from its validated profile".into());
    }
    Ok(begin..end)
}
