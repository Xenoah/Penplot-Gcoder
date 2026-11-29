//! Developer geometry probe; reads a local font, never copies it into the output.
use penplot::{
    TraceMode,
    text_outline::{list_font_faces, trace_text_with_identity},
};
use std::{fmt::Write as _, path::Path};
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("usage: text-paths FONT TEXT OUTPUT.svg".into());
    }
    let font = list_font_faces(Path::new(&args[1]))?.remove(0);
    let (art, identity) =
        trace_text_with_identity(&font, &args[2], 20., 0.01, TraceMode::Centerline)?;
    let bounds = art.strokes.iter().flat_map(|s| &s.points).fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |a, p| [a[0].min(p.x), a[1].min(p.y), a[2].max(p.x), a[3].max(p.y)],
    );
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"1600\"><rect x=\"{}\" y=\"{}\" width=\"100%\" height=\"100%\" fill=\"white\"/><g transform=\"scale(1,-1)\" fill=\"none\" stroke=\"#161616\" stroke-width=\"0.08\" stroke-linejoin=\"round\" stroke-linecap=\"round\">",
        bounds[0] - 2.,
        -bounds[3] - 2.,
        bounds[2] - bounds[0] + 4.,
        bounds[3] - bounds[1] + 4.,
        bounds[0] - 2.,
        -bounds[3] - 2.
    );
    for s in &art.strokes {
        svg.push_str("<path d=\"");
        for (i, p) in s.points.iter().enumerate() {
            write!(svg, "{}{},{} ", if i == 0 { 'M' } else { 'L' }, p.x, p.y).unwrap();
        }
        svg.push_str("\"/>");
    }
    svg.push_str("</g></svg>");
    std::fs::write(&args[3], svg).map_err(|e| e.to_string())?;
    let mut profile = penplot::Profile::default();
    profile.bed_x = 300.;
    profile.bed_y = 210.;
    let project = penplot::Project {
        layers: vec![penplot::ProjectLayer {
            name: "Vector text".into(),
            visible: true,
            strokes: art.strokes.clone(),
            raster: None,
            text: Some(penplot::TextLayer {
                content: args[2].clone(),
                font: identity,
                em_mm: 20.,
                tolerance_mm: 0.01,
                trace: TraceMode::Centerline,
                transform: [1., 0., 0., 1., 0., 0.],
            }),
        }],
        options: penplot::JobOptions {
            x: 10.,
            y: 10.,
            ..Default::default()
        },
        profile,
        import_options: Default::default(),
    };
    let bytes = project.to_json()?;
    let reopened = penplot::Project::from_json(&bytes)?;
    let output = penplot::generate(
        &penplot::plan(&art.strokes, &project.options)?,
        &project.profile,
    )?;
    let restored = penplot::generate(
        &penplot::plan(&reopened.layers[0].strokes, &reopened.options)?,
        &reopened.profile,
    )?;
    assert_eq!(output.gcode, restored.gcode);
    let output_path = Path::new(&args[3]);
    std::fs::write(output_path.with_extension("penplot"), bytes).map_err(|e| e.to_string())?;
    std::fs::write(output_path.with_extension("gcode"), output.gcode).map_err(|e| e.to_string())?;
    println!(
        "{}: {} paths, {} vertices",
        font.family,
        art.strokes.len(),
        art.strokes.iter().map(|s| s.points.len()).sum::<usize>()
    );
    Ok(())
}
