use penplot::{MachinePreset, Point, Profile, Stroke, generate, generate_with_travel};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn paths() -> [Stroke; 1] {
    [Stroke {
        points: vec![Point::new(20.0, 30.0), Point::new(40.0, 30.0)],
        layer: "Sample".into(),
        group: 0,
        closed: false,
        filled: false,
    }]
}

#[test]
fn named_presets_round_trip_and_default_heights_are_not_commandable() {
    for (preset, size) in [
        (MachinePreset::BambuP1s, 256.0),
        (MachinePreset::VoxelabAries, 200.0),
    ] {
        let p = Profile::for_machine(preset);
        assert_eq!((p.bed_x, p.bed_y), (size, size));
        assert_eq!(
            p.max_z,
            if preset == MachinePreset::BambuP1s {
                250.0
            } else {
                size
            }
        );
        assert_eq!((p.pen_down_z, p.pen_up_z), (0.0, 0.0));
        assert!(p.check_layout(&paths()).is_ok());
        let raw = serde_json::to_string(&p).unwrap();
        let (reloaded, warnings) = Profile::from_json(&raw).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(p, reloaded);
        assert!(generate(&paths(), &reloaded).is_err());
        assert!(generate(&paths(), &reloaded).is_err());
    }
    let k9 = Profile::k9();
    assert!(
        !serde_json::to_string(&k9)
            .unwrap()
            .contains("machine_preset")
    );
    assert_eq!(k9.travel_speed, 40.0);
    assert!(generate(&paths(), &k9).is_ok());
}

#[test]
fn bambu_export_gate_survives_profile_renaming_and_valid_abs_z_values() {
    let mut p = Profile::for_machine(MachinePreset::BambuP1s);
    p.pen_down_z = 2.0;
    p.pen_up_z = 6.0;
    p.name = "Renamed custom-looking file".into();
    assert!(p.validate().is_ok());
    assert!(generate(&paths(), &p).unwrap_err().contains("layout-only"));
    assert!(generate(&paths(), &p).unwrap_err().contains("layout-only"));
    p.bed_y = 256.1;
    assert!(p.check_layout(&paths()).unwrap_err().contains("nominal"));
}

#[test]
fn legacy_aries_keeps_absolute_targets_and_no_startup_or_dwell() {
    let mut p = Profile::for_machine(MachinePreset::VoxelabAries);
    p.aries_job = None;
    p.draw_speed = 10.0; // saved pre-ratio profile values
    p.pen_down_speed = 2.0;
    p.origin = penplot::Origin::LeftBottom;
    p.pen_down_z = 2.0;
    p.pen_up_z = 6.0;
    p.offset_z = 0.5;
    let job = generate(&paths(), &p).unwrap();
    let commands: Vec<_> = job.gcode.lines().filter(|s| !s.starts_with(';')).collect();
    assert_eq!(
        commands,
        [
            "G21",
            "G90",
            "G1 Z6.500 F120.000",
            "G1 X20.000 Y30.000 F1200.000",
            "G1 Z2.500 F120.000",
            "G1 X40.000 Y30.000 F600.000",
            "G1 Z6.500 F120.000",
        ]
    );
    assert!(commands.iter().all(|line| matches!(
        line.split_ascii_whitespace().next(),
        Some("G21" | "G90" | "G1")
    )));
    p.touchdown_delay = 1;
    assert!(generate(&paths(), &p).unwrap_err().contains("G4"));
    p.touchdown_delay = 0;
    p.pen_up_z = 2.0001;
    assert!(generate(&paths(), &p).unwrap_err().contains("resolution"));
}

#[test]
fn cli_creates_presets_and_does_not_write_unapproved_machine_files() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path();
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/alignment-card.svg");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_penplot"))
            .current_dir(work)
            .args(args)
            .output()
            .unwrap()
    };
    let art = sample.to_str().unwrap();
    for (profile, flag, why) in [
        ("p1s.json", "--p1s", "layout-only"),
        ("aries.json", "--aries", "measured Draw Z"),
    ] {
        assert!(run(&["profile-init", profile, flag]).status.success());
        let checked = run(&["check", "--profile", profile, "--fit", "5", art]);
        assert!(checked.status.success(), "{checked:?}");
        assert!(String::from_utf8_lossy(&checked.stdout).contains("layout only"));
        let blocked = run(&[
            "convert",
            "--profile",
            profile,
            "--calibrated",
            "--fit",
            "5",
            "-o",
            "must-not-exist.gcode",
            art,
        ]);
        assert!(!blocked.status.success());
        assert!(String::from_utf8_lossy(&blocked.stderr).contains(why));
        assert!(!work.join("must-not-exist.gcode").exists());
    }
    let mut measured = Profile::for_machine(MachinePreset::VoxelabAries);
    measured.pen_down_z = 3.0;
    measured.pen_up_z = 8.0;
    fs::write(
        work.join("measured.json"),
        serde_json::to_vec(&measured).unwrap(),
    )
    .unwrap();
    let made = run(&[
        "convert",
        "--profile",
        "measured.json",
        "--calibrated",
        "--fit",
        "95",
        "-o",
        "plot.gcode",
        art,
    ]);
    assert!(made.status.success(), "{made:?}");
    let gcode = fs::read_to_string(work.join("plot.gcode")).unwrap();
    assert!(gcode.contains("Z8.000"));
    assert!(gcode.contains("Z3.000"));
}

#[test]
fn smooth_travel_does_not_bypass_preset_export_z_or_dwell_limits() {
    let mut strokes = paths().to_vec();
    strokes[0].points = vec![Point::new(20., 5.), Point::new(25., 10.)];
    strokes.push(Stroke {
        points: vec![Point::new(30., 10.), Point::new(35., 5.)],
        ..strokes[0].clone()
    });
    let mut p1s = Profile::for_machine(MachinePreset::BambuP1s);
    p1s.pen_down_z = 2.;
    p1s.pen_up_z = 6.;
    p1s.check_layout(&strokes).unwrap();
    {
        assert!(
            generate_with_travel(&strokes, &p1s, true)
                .unwrap_err()
                .contains("layout-only")
        );
    }
    let mut aries = Profile::for_machine(MachinePreset::VoxelabAries);
    aries.pen_down_z = 2.;
    aries.pen_up_z = 6.;
    aries.offset_z = 0.5;
    let plot = generate_with_travel(&strokes, &aries, true).unwrap();
    assert_eq!(plot.curved_travel.len(), 1);

    assert!(!plot.gcode.lines().any(|line| line.starts_with("G4")));
    assert!(plot.gcode.contains("G1 Z2.500"));
    assert!(plot.gcode.contains("G1 Z6.500"));
    aries.liftup_delay = 1;
    assert!(
        generate_with_travel(&strokes, &aries, true)
            .unwrap_err()
            .contains("G4")
    );
}

#[test]
fn preset_speed_percentages_and_saved_custom_values_survive_roundtrip() {
    for profile in [
        Profile::k9(),
        Profile::for_machine(MachinePreset::BambuP1s),
        Profile::for_machine(MachinePreset::VoxelabAries),
    ] {
        assert_eq!(profile.draw_speed, profile.travel_speed * 0.75);
        assert_eq!(profile.pen_down_speed, profile.pen_up_speed * 0.5);
        let mut customized = profile;
        customized.draw_speed = 9.3;
        customized.pen_down_speed = 0.7;
        let (restored, _) =
            Profile::from_json(&serde_json::to_string(&customized).unwrap()).unwrap();
        assert_eq!(customized, restored);
    }
}

#[test]
fn p1s_sample_exclusion_rejects_points_crossings_closures_and_travel() {
    let p = Profile::for_machine(MachinePreset::BambuP1s);
    let make = |points: Vec<Point>| Stroke {
        points,
        ..paths()[0].clone()
    };
    assert!(
        p.check_layout(&[make(vec![Point::new(10., 10.)])])
            .unwrap_err()
            .contains("excluded")
    );
    // Both endpoints are outside, but the segment cuts the excluded corner.
    assert!(
        p.check_layout(&[make(vec![Point::new(0., 40.), Point::new(30., 0.)])])
            .is_err()
    );
    let mut around = make(vec![
        Point::new(0., 40.),
        Point::new(40., 40.),
        Point::new(30., 0.),
    ]);
    p.check_layout(&[around.clone()]).unwrap();
    around.closed = true;
    assert!(p.check_layout(&[around]).is_err());
    assert!(
        p.check_layout(&[
            make(vec![Point::new(0., 40.)]),
            make(vec![Point::new(30., 0.)]),
        ])
        .is_err()
    );
    assert!(
        p.check_layout(&[make(vec![Point::new(18., 10.), Point::new(18., 20.)])])
            .is_err()
    );
    p.check_layout(&[make(vec![Point::new(18.001, 10.), Point::new(18.001, 20.)])])
        .unwrap();
}

#[test]
fn p1s_exclusion_tracks_offsets_and_saved_machine_identity_without_rewriting_values() {
    let mut p = Profile::for_machine(MachinePreset::BambuP1s);
    p.max_z = 256.; // old saved profile remains readable, not silently rewritten
    p.offset_x = 5.;
    p.offset_y = -3.;
    p.origin = penplot::Origin::Center;
    p.name = "Saved P1S".into();
    let (loaded, _) = Profile::from_json(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(loaded, p);
    assert_eq!(loaded.excluded_paper_area(), Some((-5., 3., 13., 31.)));
    assert!(
        loaded
            .check_layout(&[Stroke {
                points: vec![Point::new(10., 30.)],
                ..paths()[0].clone()
            }])
            .is_err()
    );
    loaded.check_layout(&paths()).unwrap();
    assert!(loaded.export_blocker().is_some());
    assert!(Profile::k9().excluded_paper_area().is_none());
    assert!(
        Profile::for_machine(MachinePreset::VoxelabAries)
            .excluded_paper_area()
            .is_none()
    );
}
