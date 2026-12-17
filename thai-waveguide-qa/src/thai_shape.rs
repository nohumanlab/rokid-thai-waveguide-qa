use std::fmt::Write;
use ttf_parser::{Face, GlyphId, OutlineBuilder};

pub static NOTO_THAI_REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSansThai-Regular.ttf");
pub static NOTO_THAI_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSansThai-Bold.ttf");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThaiFontWeight {
    Regular,
    Bold,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShapedSvgPath {
    pub path_data: String,
    pub advance_px: f32,
}

struct SvgPathOutlineBuilder<'a> {
    out: &'a mut String,
    origin_x_px: f32,
    baseline_y_px: f32,
    scale: f32,
}

impl OutlineBuilder for SvgPathOutlineBuilder<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let sx = self.origin_x_px + x * self.scale;
        let sy = self.baseline_y_px - y * self.scale;
        let _ = write!(self.out, "M{sx:.2} {sy:.2}");
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let sx = self.origin_x_px + x * self.scale;
        let sy = self.baseline_y_px - y * self.scale;
        let _ = write!(self.out, "L{sx:.2} {sy:.2}");
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let sx1 = self.origin_x_px + x1 * self.scale;
        let sy1 = self.baseline_y_px - y1 * self.scale;
        let sx = self.origin_x_px + x * self.scale;
        let sy = self.baseline_y_px - y * self.scale;
        let _ = write!(self.out, "Q{sx1:.2} {sy1:.2} {sx:.2} {sy:.2}");
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let sx1 = self.origin_x_px + x1 * self.scale;
        let sy1 = self.baseline_y_px - y1 * self.scale;
        let sx2 = self.origin_x_px + x2 * self.scale;
        let sy2 = self.baseline_y_px - y2 * self.scale;
        let sx = self.origin_x_px + x * self.scale;
        let sy = self.baseline_y_px - y * self.scale;
        let _ = write!(
            self.out,
            "C{sx1:.2} {sy1:.2} {sx2:.2} {sy2:.2} {sx:.2} {sy:.2}"
        );
    }

    fn close(&mut self) {
        self.out.push('Z');
    }
}

/// Shape `text` via HarfBuzz/rustybuzz OpenType Thai GSUB/GPOS (`NotoSansThai`) and emit
/// exact SVG outline `<path>` geometry with cumulative glyph advance summation.
///
/// This bypasses `usvg 0.45`'s `form_glyph_clusters()` bug (`width.max(...)` instead of
/// summing advances within a multi-glyph cluster), which previously caused decomposed `Sara Am`
/// (`น + ◌้ + ำ` -> `น + ◌้ + ◌ํ + า`) in `น้ำผึ้ง` to collide with the following consonant.
pub fn shape_noto_thai_to_svg_path(
    text: &str,
    origin_x_px: f32,
    baseline_y_px: f32,
    font_px: f32,
    weight: ThaiFontWeight,
) -> Option<ShapedSvgPath> {
    let font_bytes = match weight {
        ThaiFontWeight::Regular => NOTO_THAI_REGULAR,
        ThaiFontWeight::Bold => NOTO_THAI_BOLD,
    };
    let ttf_face = Face::parse(font_bytes, 0).ok()?;
    let rb_face = rustybuzz::Face::from_slice(font_bytes, 0)?;
    let upem = f32::from(ttf_face.units_per_em());
    if upem <= 0.0 {
        return None;
    }
    let scale = font_px / upem;

    let mut buffer = rustybuzz::UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.set_direction(rustybuzz::Direction::LeftToRight);
    let shaped = rustybuzz::shape(&rb_face, &[], buffer);

    let infos = shaped.glyph_infos();
    let positions = shaped.glyph_positions();

    let mut path_data = String::with_capacity(text.len() * 64);
    let mut pen_x_fu: f32 = 0.0;
    let mut pen_y_fu: f32 = 0.0;

    for (info, pos) in infos.iter().zip(positions.iter()) {
        let gid = GlyphId(u16::try_from(info.glyph_id).ok()?);
        let gx_px = origin_x_px + (pen_x_fu + pos.x_offset as f32) * scale;
        let gy_px = baseline_y_px - (pen_y_fu + pos.y_offset as f32) * scale;

        let mut builder = SvgPathOutlineBuilder {
            out: &mut path_data,
            origin_x_px: gx_px,
            baseline_y_px: gy_px,
            scale,
        };
        let _ = ttf_face.outline_glyph(gid, &mut builder);

        pen_x_fu += pos.x_advance as f32;
        pen_y_fu += pos.y_advance as f32;
    }

    Some(ShapedSvgPath {
        path_data,
        advance_px: pen_x_fu * scale,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThaiTextStyle<'a> {
    pub font_px: f32,
    pub weight: ThaiFontWeight,
    pub fill: &'a str,
    pub fill_opacity: Option<f32>,
}

/// Emit an SVG `<path>` element for HarfBuzz-shaped Thai/mixed text, preserving
/// exact `x_advance` positioning and monochrome `#40FF5E` fill opacity.
pub fn write_shaped_thai_svg_element(
    svg: &mut String,
    text: &str,
    x_px: f32,
    baseline_y_px: f32,
    style: ThaiTextStyle<'_>,
) {
    if let Some(shaped) = shape_noto_thai_to_svg_path(
        text,
        x_px,
        baseline_y_px,
        style.font_px,
        style.weight,
    ) && !shaped.path_data.is_empty()
    {
        if let Some(op) = style.fill_opacity {
            let _ = writeln!(
                svg,
                "  <path d=\"{}\" fill=\"{}\" fill-opacity=\"{op:.2}\"/>",
                shaped.path_data, style.fill
            );
        } else {
            let _ = writeln!(
                svg,
                "  <path d=\"{}\" fill=\"{}\"/>",
                shaped.path_data, style.fill
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_sara_am_cumulatively_for_regular_bold_and_empty_inputs() {
        let empty = shape_noto_thai_to_svg_path("", 0.0, 0.0, 18.0, ThaiFontWeight::Regular)
            .expect("empty shape should succeed");
        assert!(empty.path_data.is_empty());
        assert_eq!(empty.advance_px, 0.0);

        let reg = shape_noto_thai_to_svg_path("น้ำผึ้ง", 10.0, 40.0, 20.0, ThaiFontWeight::Regular)
            .expect("regular shape");
        let bold = shape_noto_thai_to_svg_path("น้ำผึ้ง", 10.0, 40.0, 20.0, ThaiFontWeight::Bold)
            .expect("bold shape");
        assert!(reg.path_data.starts_with('M'));
        assert!(bold.path_data.starts_with('M'));
        assert!(reg.advance_px > 35.0 && bold.advance_px > 35.0);

        let mut svg = String::new();
        write_shaped_thai_svg_element(
            &mut svg,
            "น้ำผึ้ง",
            12.0,
            30.0,
            ThaiTextStyle {
                font_px: 20.0,
                weight: ThaiFontWeight::Regular,
                fill: "#40ff5e",
                fill_opacity: Some(0.75),
            },
        );
        assert!(svg.contains("<path d=\"M"));
        assert!(svg.contains("fill-opacity=\"0.75\""));

        // Edge cases: orphaned combining marks, null byte, and non-Thai symbols must never panic.
        for edge in ["\u{0E48}\u{0E49}", "a\0b", "🎉", "\u{200B}"] {
            let res = shape_noto_thai_to_svg_path(edge, 0.0, 0.0, 18.0, ThaiFontWeight::Regular);
            assert!(res.is_some(), "edge input must shape safely without panic");
        }
    }
}
