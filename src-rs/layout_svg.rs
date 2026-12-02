//! Exchange the placed ink geometry with a machine-specific pen CAM.
use crate::{Point, Profile, Stroke, ink_rgb};
use std::fmt::Write as _;

pub struct LayoutSvg {
    pub svg: String,
    pub width: f64,
    pub height: f64,
    pub center: Point,
}

impl LayoutSvg {
    pub fn placement(&self) -> String {
        format!(
            "W {:.3} × H {:.3} mm · CX {:.3} CY {:.3} mm",
            self.width, self.height, self.center.x, self.center.y
        )
    }
}

pub fn layout_svg(paths: &[Stroke], profile: &Profile) -> Result<LayoutSvg, String> {
    profile.check_layout(paths)?;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}mm\" height=\"{}mm\" viewBox=\"0 0 {} {}\">\n",
        profile.bed_x, profile.bed_y, profile.bed_x, profile.bed_y
    );
    let mut bounds: Option<(Point, Point)> = None;
    for path in paths.iter().filter(|p| p.points.len() >= 2) {
        let [r, g, b] = ink_rgb(&path.layer).unwrap_or([0; 3]);
        write!(
            svg,
            "<path fill=\"none\" stroke=\"#{r:02X}{g:02X}{b:02X}\" d=\""
        )
        .unwrap();
        for (index, &p) in path.points.iter().enumerate() {
            let (min, max) = bounds.get_or_insert((p, p));
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
            let op = if index == 0 { 'M' } else { 'L' };
            write!(svg, "{op}{} {} ", p.x, profile.bed_y - p.y).unwrap();
        }
        if path.closed {
            svg.push('Z');
        }
        svg.push_str("\"/>\n");
    }
    let (min, max) = bounds.ok_or("No drawable paths remain")?;
    let mut layout = LayoutSvg {
        svg,
        width: max.x - min.x,
        height: max.y - min.y,
        center: Point::new((min.x + max.x) * 0.5, (min.y + max.y) * 0.5),
    };
    let placement = layout.placement();
    writeln!(
        layout.svg,
        "<desc>Ink bounds on paper, front-left origin: {placement}</desc>\n</svg>"
    )
    .unwrap();
    Ok(layout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MachinePreset;

    #[test]
    fn svg_preserves_paper_axes_closed_paths_and_only_sanitized_ink() {
        let mut profile = Profile::for_machine(MachinePreset::BambuP1s);
        profile.offset_x = 3.;
        let mut path = Stroke {
            points: vec![
                Point::new(45., 60.),
                Point::new(55., 80.),
                Point::new(90., 70.),
            ],
            closed: true,
            filled: false,
            group: 0,
            layer: "0:#cc5500".into(),
        };
        let svg = layout_svg(&[path.clone()], &profile).unwrap();
        assert_eq!(svg.center, Point::new(67.5, 70.));
        assert!(svg.svg.contains("width=\"256mm\""));
        assert!(svg.svg.contains("M45 196 L55 176 L90 186 Z"));
        assert!(svg.svg.contains("stroke=\"#CC5500\""));
        path.layer = "<script>".into();
        assert!(
            !layout_svg(&[path.clone()], &profile)
                .unwrap()
                .svg
                .contains("<script>")
        );
        path.points[0] = Point::new(2., 2.);
        assert!(layout_svg(&[path], &profile).is_err());
        assert!(profile.export_blocker().is_some());
    }
}
