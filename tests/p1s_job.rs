use penplot::{
    MachinePreset, P1sJob, Point, Profile, Stroke, generate, generate_with_travel, p1s_package,
    save_plot_file,
};
use std::{
    fs,
    io::{Cursor, Read},
};

fn measured() -> Profile {
    let mut p = Profile::for_machine(MachinePreset::BambuP1s);
    p.pen_down_z = 5.;
    p.pen_up_z = 9.;
    p.p1s_job = Some(P1sJob {
        measured: true,
        setup_verified: true,
        contact_z: 6.,
        station_x: 128.,
        station_y: 90.,
        left: 10.,
        right: 8.,
        front: 10.,
        back: 8.,
    });
    p
}
fn line(a: (f64, f64), b: (f64, f64)) -> Stroke {
    Stroke {
        points: vec![Point::new(a.0, a.1), Point::new(b.0, b.1)],
        layer: "#24697A".into(),
        closed: false,
        filled: false,
        group: 0,
    }
}
#[test]
fn native_plate_contains_the_exact_snapshot_and_safe_setup_order() {
    let mut p = measured();
    p.offset_x = 2.5;
    p.offset_y = -1.25;
    let path = line((111., 88.), (145.5, 113.));
    let routes = [path, line((154., 109.), (170., 89.))];
    let out = generate_with_travel(&routes, &p, true).unwrap();
    let code = &out.gcode;
    assert_eq!(code.lines().filter(|l| *l == "M400 U1").count(), 2);
    let range = p.plot_command_range(code).unwrap();
    assert!(
        code[..range.start].contains(
            "M104 S0\nM140 S0\nM73 P0\nG28\nM104 S0\nM140 S0\nM1002 gcode_claim_action : 0"
        )
    );
    assert!(code[..range.start].contains("M400\nM400 U1\nM104 S0\nM140 S0"));
    assert!(code[range.clone()].contains("G1 X113.500 Y86.750 F1200.000"));
    assert!(code[range].ends_with("G1 Z16.000 F120.000\nG1 X128.000 Y90.000 F1200.000\n"));
    for l in code.lines().filter(|l| !l.starts_with(';')) {
        assert!(!l.split_whitespace().any(|w| w.starts_with('E')));
        assert!(!l.starts_with("M109") && !l.starts_with("M190") && !l.starts_with("M620"));
        if l.starts_with("M104") || l.starts_with("M140") {
            assert!(l.ends_with(" S0"));
        }
    }
    let bytes = p1s_package(&out, &p).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut plate = String::new();
    archive
        .by_name("Metadata/plate_1.gcode")
        .unwrap()
        .read_to_string(&mut plate)
        .unwrap();
    assert_eq!(plate.as_bytes(), code.as_bytes());
    let mut checksum = String::new();
    archive
        .by_name("Metadata/plate_1.gcode.md5")
        .unwrap()
        .read_to_string(&mut checksum)
        .unwrap();
    assert_eq!(checksum, format!("{:X}", md5::compute(plate.as_bytes())));
    let mut meta = String::new();
    archive
        .by_name("Metadata/plate_1.json")
        .unwrap()
        .read_to_string(&mut meta)
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&meta).unwrap()["bbox_all"],
        serde_json::json!([111., 88., 170., 113.])
    );
    assert!(archive.by_name("Metadata/penplot-license.txt").is_ok());
}
#[test]
fn unmeasured_legacy_wrong_heights_and_envelope_crossings_block_output() {
    let mut p = measured();
    let legacy = serde_json::to_value(&p).unwrap();
    let mut old = legacy.clone();
    old.as_object_mut().unwrap().remove("p1s_job");
    let (restored, _) = Profile::from_json(&old.to_string()).unwrap();
    assert!(restored.export_blocker().is_some());
    assert_eq!(restored.pen_down_z, 5.);
    p.p1s_job.as_mut().unwrap().measured = false;
    assert!(p.export_blocker().is_some());
    p = measured();
    p.p1s_job.as_mut().unwrap().setup_verified = false;
    assert!(p.export_blocker().unwrap().contains("manual pauses"));
    p = measured();
    p.pen_up_z = 6.;
    assert!(p.export_blocker().is_some());
    p = measured();
    p.offset_y = 20.;
    assert!(p.export_blocker().is_some());
    p = measured();
    let cross = line((21., 42.), (34., 27.));
    p.check_layout(std::slice::from_ref(&cross)).unwrap();
    assert!(generate(&[cross], &p).unwrap_err().contains("excluded"));
    p.p1s_job.as_mut().unwrap().station_x = 20.;
    p.p1s_job.as_mut().unwrap().station_y = 45.;
    assert!(generate(&[line((36., 15.), (80., 90.))], &p).is_err()); // fitting station to first
    assert!(generate(&[line((80., 90.), (36., 15.))], &p).is_err()); // last to removal station
    p.p1s_job.as_mut().unwrap().station_x = 2.;
    assert!(p.export_blocker().is_some());
}
#[test]
fn edited_plate_or_wrong_suffix_cannot_be_saved() {
    let p = measured();
    let dir = tempfile::tempdir().unwrap();
    let mut out = generate(&[line((80., 90.), (100., 110.))], &p).unwrap();
    let raw = dir.path().join("test.gcode");
    assert!(save_plot_file(&raw, &out, &p, false).is_err());
    assert!(!raw.exists());
    let original = out.gcode.clone();
    for modified in [
        original.replace("M400 U1", "G4 S5"),
        original.replace("G1 X80.000", "G1 X8e1"),
        original.replace("G1 X80.000", "G1 X3.000"),
        original.replace("G1 X80.000", "M104 S220\nG1 X80.000"),
    ] {
        out.gcode = modified;
        assert!(p1s_package(&out, &p).is_err());
    }
}
#[test]
fn cli_exports_only_checked_packages_including_color_passes() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("p.json");
    fs::write(&p, serde_json::to_vec(&measured()).unwrap()).unwrap();
    let cmd = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_penplot"))
            .args(["convert", "--calibrated", "--profile"])
            .arg(&p)
            .args(["--fit", "75"])
            .args(args)
            .arg("examples/alignment-card.svg")
            .output()
            .unwrap()
            .status
    };
    let path = d.path().join("art.gcode.3mf");
    assert!(cmd(&["-o", path.to_str().unwrap()]).success());
    assert!(!cmd(&["-o", path.to_str().unwrap()]).success());
    let colors = d.path().join("passes");
    assert!(cmd(&["--colors-dir", colors.to_str().unwrap()]).success());
    assert!(colors.join("P01.gcode.3mf").exists());
    assert!(!colors.join("P01.GCODE").exists());
    assert!(
        fs::read_to_string(colors.join("PENS.txt"))
            .unwrap()
            .contains("holder removed")
    );
}
