//! Native single-plate sliced 3MF. All metadata and thumbnails belong to the current job.
//! OPC relationships follow the MIT-licensed P1S Pen Plotter reference (see licenses/).
use crate::{Output, Point, Profile};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

const NOTICE: &str = include_str!("../licenses/p1s-pen-plotter-MIT.txt");
const SETTINGS: &str = r##"{"name":"project_settings","from":"project","version":"02.08.02.61","printer_technology":"FFF","printer_model":"Bambu Lab P1S","printer_variant":"0.4","printer_settings_id":"Bambu Lab P1S 0.4 nozzle","nozzle_diameter":["0.4"],"printable_area":["0x0","256x0","256x256","0x256"],"printable_height":"250","bed_exclude_area":["0x0","18x0","18x28","0x28"],"curr_bed_type":"Textured PEI Plate","filament_type":["PLA"],"filament_colour":["#202020"],"filament_settings_id":["Generic PLA"],"machine_start_gcode":"","machine_end_gcode":"","change_filament_gcode":"","layer_change_gcode":"","before_layer_change_gcode":"","timelapse_gcode":""}"##;
const MODEL: &str = r#"<?xml version="1.0" encoding="UTF-8"?><model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:BambuStudio="http://schemas.bambulab.com/package/2021"><metadata name="BambuStudio:3mfVersion">1</metadata><metadata name="Application">BambuStudio-02.08.02.61</metadata><metadata name="Designer">Penplot-Gcoder</metadata><metadata name="Title">P1S pen plot</metadata><resources/><build/></model>"#;
const SLICE: &str = r##"<?xml version="1.0" encoding="UTF-8"?><config><header><header_item key="X-BBL-Client-Type" value="slicer"/><header_item key="X-BBL-Client-Version" value="02.08.02.61"/></header><plate><metadata key="index" value="1"/><metadata key="printer_model_id" value="C12"/><metadata key="nozzle_diameters" value="0.4"/><metadata key="extruder_type" value="0"/><metadata key="nozzle_volume_type" value="0"/><metadata key="timelapse_type" value="0"/><metadata key="weight" value="0"/><metadata key="pause_count" value="2"/><metadata key="filament_maps" value="1"/><filament id="1" type="PLA" color="#202020" used_m="0" used_g="0"/><nozzle id="0" extruder_id="1" nozzle_diameter="0.4" volume_type="Standard"/></plate></config>"##;

fn draw(img: &mut RgbImage, a: Point, b: Point) {
    let pixel = |p: Point| {
        (
            (p.x * 255. / 256.).round().clamp(0., 255.) as i32,
            ((256. - p.y) * 255. / 256.).round().clamp(0., 255.) as i32,
        )
    };
    let ((x, y), (ex, ey)) = (pixel(a), pixel(b));
    let steps = (ex - x).abs().max((ey - y).abs()).max(1);
    for i in 0..=steps {
        let t = f64::from(i) / f64::from(steps);
        img.put_pixel(
            (f64::from(x) + f64::from(ex - x) * t).round() as u32,
            (f64::from(y) + f64::from(ey - y) * t).round() as u32,
            Rgb([32; 3]),
        );
    }
}
fn png(image: DynamicImage) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    image
        .write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(buf.into_inner())
}

pub fn package(output: &Output, p: &Profile) -> Result<Vec<u8>, String> {
    p.validate()?;
    let mut image = RgbImage::from_pixel(256, 256, Rgb([255; 3]));
    let mut bbox = [256_f64, 256., 0., 0.];
    crate::p1s::inspect(&output.gcode, p, |a, b| {
        draw(&mut image, a, b);
        for pt in [a, b] {
            bbox[0] = bbox[0].min(pt.x);
            bbox[1] = bbox[1].min(pt.y);
            bbox[2] = bbox[2].max(pt.x);
            bbox[3] = bbox[3].max(pt.y);
        }
    })?;
    let image = DynamicImage::ImageRgb8(image);
    let small = png(image.thumbnail(128, 128))?;
    let full = png(image)?;
    let plate = serde_json::json!({
        "version": 2,
        "bbox_all": bbox,
        "bbox_objects": [],
        "bed_type": "textured_plate",
        "filament_colors": ["#202020"],
        "filament_ids": [0],
        "first_extruder": 0,
        "first_layer_time": 0,
        "is_seq_print": false,
        "nozzle_diameter": 0.4
    })
    .to_string();
    let checksum = format!("{:X}", md5::compute(output.gcode.as_bytes()));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in [
        ("[Content_Types].xml", CONTENT_TYPES.as_bytes()),
        ("_rels/.rels", RELS.as_bytes()),
        ("3D/3dmodel.model", MODEL.as_bytes()),
        ("Metadata/model_settings.config", MODEL_SETTINGS.as_bytes()),
        (
            "Metadata/_rels/model_settings.config.rels",
            MODEL_SETTINGS_RELS.as_bytes(),
        ),
        ("Metadata/slice_info.config", SLICE.as_bytes()),
        ("Metadata/project_settings.config", SETTINGS.as_bytes()),
        ("Metadata/plate_1.gcode", output.gcode.as_bytes()),
        ("Metadata/plate_1.gcode.md5", checksum.as_bytes()),
        ("Metadata/plate_1.png", &full),
        ("Metadata/plate_no_light_1.png", &full),
        ("Metadata/top_1.png", &full),
        ("Metadata/pick_1.png", &full),
        ("Metadata/plate_1_small.png", &small),
        ("Metadata/plate_1.json", plate.as_bytes()),
        (
            "Metadata/filament_sequence.json",
            br#"{"plate_1":{"nozzle_sequence":[0],"optimal_assignment":[0],"sequence":[1]}}"#,
        ),
        ("Metadata/penplot-license.txt", NOTICE.as_bytes()),
    ] {
        zip.start_file(name, options).map_err(|e| e.to_string())?;
        zip.write_all(data).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

const CONTENT_TYPES: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
 <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
 <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
 <Default Extension="png" ContentType="image/png"/>
 <Default Extension="gcode" ContentType="text/x.gcode"/>
</Types>
"##;

const RELS: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
 <Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
 <Relationship Target="/Metadata/plate_1.png" Id="rel-2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/>
 <Relationship Target="/Metadata/plate_1.png" Id="rel-4" Type="http://schemas.bambulab.com/package/2021/cover-thumbnail-middle"/>
 <Relationship Target="/Metadata/plate_1_small.png" Id="rel-5" Type="http://schemas.bambulab.com/package/2021/cover-thumbnail-small"/>
</Relationships>
"##;

const MODEL_SETTINGS_RELS: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
 <Relationship Target="/Metadata/plate_1.gcode" Id="rel-1" Type="http://schemas.bambulab.com/package/2021/gcode"/>
</Relationships>
"##;

const MODEL_SETTINGS: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<config>
  <plate>
    <metadata key="plater_id" value="1"/>
    <metadata key="plater_name" value=""/>
    <metadata key="locked" value="false"/>
    <metadata key="filament_map_mode" value="Auto For Flush"/>
    <metadata key="filament_maps" value="1"/>
    <metadata key="filament_volume_maps" value="0"/>
    <metadata key="gcode_file" value="Metadata/plate_1.gcode"/>
    <metadata key="thumbnail_file" value="Metadata/plate_1.png"/>
    <metadata key="thumbnail_no_light_file" value="Metadata/plate_no_light_1.png"/>
    <metadata key="top_file" value="Metadata/top_1.png"/>
    <metadata key="pick_file" value="Metadata/pick_1.png"/>
    <metadata key="pattern_bbox_file" value="Metadata/plate_1.json"/>
  </plate>
</config>
"##;
