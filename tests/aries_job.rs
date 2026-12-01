use penplot::{
    MachinePreset, Origin, Point, Profile, Project, Stroke, color_jobs, generate, generate_air_run,
    generate_with_travel,
};

fn profile() -> Profile {
    let mut p = Profile::for_machine(MachinePreset::VoxelabAries);
    p.pen_down_z = 12.0;
    p.pen_up_z = 16.0;
    p
}
fn routes() -> Vec<Stroke> {
    vec![
        Stroke {
            points: vec![Point::new(85., 90.), Point::new(95., 90.)],
            layer: "Ink:#FF0000".into(),
            group: 0,
            closed: false,
            filled: false,
        },
        Stroke {
            points: vec![Point::new(105., 110.), Point::new(115., 110.)],
            layer: "Ink:#0000FF".into(),
            group: 1,
            closed: false,
            filled: false,
        },
    ]
}
#[test]
fn cold_job_is_centered_and_has_no_heating_extrusion_or_unrequested_homing() {
    let p = profile();
    assert_eq!(p.origin, Origin::Center);
    let job = generate(&routes(), &p).unwrap();
    assert!(
        job.gcode
            .contains("M603 MINX-15.000 MAXX15.000 MINY-10.000 MAXY10.000 Z16.000 T0\n")
    );
    assert!(job.gcode.contains("G1 X-15.000 Y-10.000 F1200.000"));
    assert!(job.gcode.contains("G1 X15.000 Y10.000 F600.000"));
    for line in job.gcode.lines().filter(|l| !l.starts_with(';')) {
        let command = line.split_ascii_whitespace().next().unwrap_or("");
        assert!(
            matches!(
                command,
                "M603" | "M104" | "M140" | "M107" | "M108" | "G90" | "G1"
            ),
            "{line}"
        );
        if matches!(command, "M104" | "M140") {
            assert!(line.ends_with(" S0 T0"));
        }
        assert!(!line.split_ascii_whitespace().any(|t| t.starts_with('E')));
    }
    assert!(job.gcode.ends_with("M104 S0 T0\nM140 S0 T0\n"));
}
#[test]
fn homing_and_park_are_explicit_separate_from_the_plot_and_stay_within_configured_setup_z() {
    let mut p = profile();
    let j = p.aries_job.as_mut().unwrap();
    j.home_before_run = true;
    j.park_after_run = true;
    j.home_clearance_z = 60.;
    let out = generate(&routes(), &p).unwrap();
    let range = p.plot_command_range(&out.gcode).unwrap();
    assert!(
        out.gcode[..range.start]
            .contains("G28\nM132 X Y Z A B\nG1 Z60.000 F120.000\nG161 X Y F1200.000\n")
    );
    assert!(out.gcode[..range.start].contains("Z60.000 T0"));
    assert!(!out.gcode[range.clone()].contains("G28"));
    assert!(out.gcode[range.end..].contains("G162 Z F120.000\nG28 X Y\nM132 X Y A B\n"));
    p.aries_job.as_mut().unwrap().home_clearance_z = 15.;
    assert!(generate(&routes(), &p).unwrap_err().contains("Clearance Z"));
    p.aries_job.as_mut().unwrap().home_clearance_z = 201.;
    assert!(generate(&routes(), &p).is_err());
}
#[test]
fn preview_boundary_does_not_accept_injected_or_altered_setup() {
    let p = profile();
    let text = generate(&routes(), &p).unwrap().gcode;
    for forged in [
        text.replace("M104 S0 T0", "M104 S220 T0"),
        text.replace("MINX-15.000", "MINX0.000"),
        format!("G28\n{text}"),
        format!("{text}G1 X0 Y0\n"),
    ] {
        assert!(p.plot_command_range(&forged).is_err());
    }
}
#[test]
fn air_run_and_color_passes_keep_the_same_paper_frame_and_enclose_every_curved_move() {
    let p = profile();
    let paths = routes();
    let combined = generate_with_travel(&paths, &p, false, true).unwrap();
    let air = generate_air_run(&paths, &p).unwrap();
    assert!(!air.gcode.contains("G1 Z12.000"));
    for pass in color_jobs(&paths, &p, false, true).unwrap() {
        for line in pass.output.gcode.lines().filter(|l| l.starts_with("G1 X")) {
            assert!(combined.gcode.lines().any(|all| all == line));
        }
    }
    let line = combined
        .gcode
        .lines()
        .find(|l| l.starts_with("M603"))
        .unwrap();
    let values: Vec<f64> = line
        .split_whitespace()
        .skip(1)
        .take(5)
        .map(|t| {
            t.trim_start_matches(|c: char| c.is_ascii_uppercase())
                .parse()
                .unwrap()
        })
        .collect();
    for line in combined.gcode.lines().filter(|l| l.starts_with("G1 X")) {
        let mut words = line.split_whitespace().skip(1);
        let x: f64 = words.next().unwrap()[1..].parse().unwrap();
        let y: f64 = words.next().unwrap()[1..].parse().unwrap();
        assert!((values[0]..=values[1]).contains(&x));
        assert!((values[2]..=values[3]).contains(&y));
    }
}
#[test]
fn saved_old_profiles_remain_unchanged_and_new_projects_round_trip_cold_job_options() {
    let mut p = profile();
    p.aries_job = None;
    p.origin = Origin::LeftBottom;
    let text = serde_json::to_string(&p).unwrap();
    assert!(!text.contains("aries_job"));
    let (old, _) = Profile::from_json(&text).unwrap();
    assert_eq!(old, p);
    assert!(
        generate(&routes(), &old)
            .unwrap()
            .gcode
            .contains("G21\nG90\n")
    );
    assert!(!generate(&routes(), &old).unwrap().gcode.contains("M603"));
    let mut project =
        Project::from_json(include_bytes!("../examples/engraving-text.penplot")).unwrap();
    project.profile = profile();
    project.profile.aries_job.as_mut().unwrap().home_before_run = true;
    let restored = Project::from_json(&project.to_json().unwrap()).unwrap();
    assert_eq!(project.profile, restored.profile);
    assert_eq!(
        generate(&routes(), &project.profile).unwrap().gcode,
        generate(&routes(), &restored.profile).unwrap().gcode
    );
}
#[test]
fn dialect_cannot_be_applied_to_other_machines_or_bypass_unmeasured_z() {
    let mut p = Profile::for_machine(MachinePreset::VoxelabAries);
    assert!(generate(&routes(), &p).is_err());
    p.aries_job.as_mut().unwrap().home_before_run = true;
    assert!(generate_air_run(&routes(), &p).is_err());
    p = profile();
    p.origin = Origin::LeftBottom;
    assert!(p.validate().is_err());
    p = profile();
    p.machine_preset = Some(MachinePreset::BambuP1s);
    assert!(p.validate().is_err());
    p = Profile::k9();
    p.aries_job = Some(Default::default());
    assert!(p.validate().is_err());
}
