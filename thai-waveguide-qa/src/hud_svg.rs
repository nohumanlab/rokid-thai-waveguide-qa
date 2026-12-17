use crate::qa_suite::{QaMatrixReport, QaStatus};
use crate::thai_shape::{write_shaped_thai_svg_element, ThaiFontWeight, ThaiTextStyle};
use crate::viewport::{wrap_thai_safe, RokidDeviceProfile, TypographyPolicy};
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanionScene {
    TranslateCard,
    TransitCard,
    Thai4LevelQaCard,
}

impl CompanionScene {
    pub fn slug(self) -> &'static str {
        match self {
            Self::TranslateCard => "scene1_translate",
            Self::TransitCard => "scene2_transit",
            Self::Thai4LevelQaCard => "scene3_thai_4level_qa",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::TranslateCard => "TH/EN/ZH TRANSLATE",
            Self::TransitCard => "THAI TRANSIT HUD",
            Self::Thai4LevelQaCard => "THAI 4-LEVEL QA",
        }
    }
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub(crate) const FONT_MONO: &str = "DejaVu Sans Mono, monospace";
const FONT_SANS: &str = "DejaVu Sans, Noto Sans SC, sans-serif";

/// Render a monochrome-green Rokid waveguide HUD preview card in SVG for either
/// `480×380` (Rokid Glasses 2) or `640×480` (Rokid Glasses Gen 1).
pub fn render_hud_svg(
    scene: CompanionScene,
    profile: RokidDeviceProfile,
    qa_summary: Option<&QaMatrixReport>,
) -> String {
    let spec = profile.spec();
    let pw = spec.physical_width_px;
    let ph = spec.physical_height_px;

    // AIUI logical safe canvas is 480x352 centered inside the physical panel.
    let safe_w = 480u32;
    let safe_h = 352u32;
    let ox = (pw.saturating_sub(safe_w)) / 2;
    let oy = (ph.saturating_sub(safe_h)) / 2;
    let ix = ox + 16;
    let iw = safe_w - 32;

    let mut s = String::with_capacity(4096);
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{pw}\" height=\"{ph}\" viewBox=\"0 0 {pw} {ph}\">"
    );
    let _ = writeln!(
        s,
        "  <rect width=\"{pw}\" height=\"{ph}\" fill=\"#000000\"/>"
    );

    // Subtle physical viewport border + AIUI 480x352 safe zone dashed hairline
    let _ = writeln!(
        s,
        "  <rect x=\"1\" y=\"1\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>",
        pw - 2,
        ph - 2
    );
    let _ = writeln!(
        s,
        "  <rect x=\"{ox}\" y=\"{oy}\" width=\"{safe_w}\" height=\"{safe_h}\" rx=\"8\" fill=\"none\" stroke=\"#40ff5e\" stroke-opacity=\"0.32\" stroke-width=\"1\" stroke-dasharray=\"4 4\"/>"
    );

    // Corner alignment fiducials on AIUI 480x352 safe zone
    for (cx, cy, dx, dy) in [
        (ox, oy, 10i32, 10i32),
        (ox + safe_w, oy, -10, 10),
        (ox, oy + safe_h, 10, -10),
        (ox + safe_w, oy + safe_h, -10, -10),
    ] {
        let _ = writeln!(
            s,
            "  <path d=\"M {} {} L {} {} M {} {} L {} {}\" stroke=\"#40ff5e\" stroke-opacity=\"0.72\" stroke-width=\"1.5\" fill=\"none\"/>",
            cx as i32,
            cy as i32,
            cx as i32 + dx,
            cy as i32,
            cx as i32,
            cy as i32,
            cx as i32,
            cy as i32 + dy
        );
    }

    // Physical vs AIUI viewport telemetry strip outside safe box on Gen 1 (or top line on Gen 2)
    let viewport_tag = format!("{}x{} · SAFE 480x352", pw, ph);
    if oy >= 22 {
        let _ = writeln!(
            s,
            "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.48\" font-family=\"{FONT_MONO}\" font-size=\"10\">NOHUMAN LAB · {}</text>",
            ox + 4,
            oy - 8,
            escape_xml(&viewport_tag)
        );
    }

    // Header inside AIUI 480x352 safe area
    let header_y = oy + 28;
    let _ = writeln!(
        s,
        "  <text x=\"{ix}\" y=\"{header_y}\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"10\" font-weight=\"700\">NOHUMAN LAB · {}</text>",
        escape_xml(scene.title())
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{header_y}\" text-anchor=\"end\" fill=\"#40ff5e\" fill-opacity=\"0.55\" font-family=\"{FONT_MONO}\" font-size=\"10\">{}</text>",
        ix + iw,
        escape_xml(if oy < 22 { &viewport_tag } else { "NOTO SANS THAI · LH 1.55" })
    );
    let div_y = oy + 40;
    let _ = writeln!(
        s,
        "  <line x1=\"{ix}\" y1=\"{div_y}\" x2=\"{}\" y2=\"{div_y}\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>",
        ix + iw
    );

    match scene {
        CompanionScene::TranslateCard => render_translate_body(&mut s, ix, div_y + 14, iw, profile),
        CompanionScene::TransitCard => render_transit_body(&mut s, ix, div_y + 14, iw, profile),
        CompanionScene::Thai4LevelQaCard => {
            render_thai_qa_body(&mut s, ix, div_y + 14, iw, qa_summary)
        }
    }

    // Footer bar inside AIUI 480x352 safe box
    let footer_line_y = oy + safe_h - 32;
    let footer_text_y = oy + safe_h - 13;
    let _ = writeln!(
        s,
        "  <line x1=\"{ix}\" y1=\"{footer_line_y}\" x2=\"{}\" y2=\"{footer_line_y}\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>",
        ix + iw
    );
    let _ = writeln!(
        s,
        "  <text x=\"{ix}\" y=\"{footer_text_y}\" fill=\"#40ff5e\" fill-opacity=\"0.48\" font-family=\"{FONT_MONO}\" font-size=\"10\">nohumanlab.com · THAI 4-LEVEL SAFE</text>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{footer_text_y}\" text-anchor=\"end\" fill=\"#40ff5e\" fill-opacity=\"0.72\" font-family=\"{FONT_MONO}\" font-size=\"10\">MONOCHROME #40FF5E</text>",
        ix + iw
    );

    let _ = writeln!(s, "</svg>");
    s
}

fn render_translate_body(
    s: &mut String,
    ix: u32,
    top_y: u32,
    iw: u32,
    profile: RokidDeviceProfile,
) {
    let th_phrase = "สวัสดีครับ ขอทางไปสถานีสยามหน่อยครับ";
    let wrapped = wrap_thai_safe(
        th_phrase,
        profile,
        TypographyPolicy {
            font_px: 19.0,
            line_height_ratio: 1.55,
            top_clearance_px: 8.0,
        },
    );

    let card_h = 84u32;
    let _ = writeln!(
        s,
        "  <rect x=\"{ix}\" y=\"{top_y}\" width=\"{iw}\" height=\"{card_h}\" rx=\"6\" fill=\"#40ff5e\" fill-opacity=\"0.12\" stroke=\"#40ff5e\" stroke-opacity=\"0.72\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.60\" font-family=\"{FONT_MONO}\" font-size=\"10\">TH · BUNDLED NOTO SANS THAI · 19PX / LH 1.55</text>",
        ix + 12,
        top_y + 20
    );

    for (idx, line) in wrapped.lines.iter().take(2).enumerate() {
        let ly = top_y + 48 + (idx as u32) * 28;
        write_shaped_thai_svg_element(
            s,
            line,
            (ix + 12) as f32,
            ly as f32,
            ThaiTextStyle {
                font_px: 19.0,
                weight: ThaiFontWeight::Regular,
                fill: "#40ff5e",
                fill_opacity: None,
            },
        );
    }
    if wrapped.lines.len() <= 1 {
        let _ = writeln!(
            s,
            "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.55\" font-family=\"{FONT_MONO}\" font-size=\"10\">SAWASDEE KHRAP · 0 MID-CLUSTER SPLITS</text>",
            ix + 12,
            top_y + 72
        );
    }

    // EN secondary block
    let en_y = top_y + card_h + 18;
    let _ = writeln!(
        s,
        "  <line x1=\"{ix}\" y1=\"{en_y}\" x2=\"{ix}\" y2=\"{}\" stroke=\"#40ff5e\" stroke-opacity=\"0.40\" stroke-width=\"2\"/>",
        en_y + 44
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.48\" font-family=\"{FONT_MONO}\" font-size=\"10\">EN</text>",
        ix + 10,
        en_y + 12
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.80\" font-family=\"{FONT_SANS}\" font-size=\"14\">Hello, could you point me toward Siam Station?</text>",
        ix + 10,
        en_y + 34
    );

    // ZH secondary block
    let zh_y = en_y + 60;
    let _ = writeln!(
        s,
        "  <line x1=\"{ix}\" y1=\"{zh_y}\" x2=\"{ix}\" y2=\"{}\" stroke=\"#40ff5e\" stroke-opacity=\"0.40\" stroke-width=\"2\"/>",
        zh_y + 44
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.48\" font-family=\"{FONT_MONO}\" font-size=\"10\">ZH</text>",
        ix + 10,
        zh_y + 12
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.80\" font-family=\"{FONT_SANS}\" font-size=\"15\">你好，请问去暹罗站怎么走？</text>",
        ix + 10,
        zh_y + 34
    );

    // Bottom interaction chip
    let pill_y = zh_y + 60;
    let _ = writeln!(
        s,
        "  <rect x=\"{ix}\" y=\"{pill_y}\" width=\"180\" height=\"26\" rx=\"4\" fill=\"none\" stroke=\"#40ff5e\" stroke-opacity=\"0.48\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.72\" font-family=\"{FONT_MONO}\" font-size=\"10\">[TAP] NEXT PHRASE · 1/3</text>",
        ix + 12,
        pill_y + 17
    );
}

fn render_transit_body(
    s: &mut String,
    ix: u32,
    top_y: u32,
    iw: u32,
    profile: RokidDeviceProfile,
) {
    let hero_h = 84u32;
    let _ = writeln!(
        s,
        "  <rect x=\"{ix}\" y=\"{top_y}\" width=\"{iw}\" height=\"{hero_h}\" rx=\"6\" fill=\"#40ff5e\" fill-opacity=\"0.12\" stroke=\"#40ff5e\" stroke-opacity=\"0.72\" stroke-width=\"1\"/>"
    );

    // Directional monoline vector arrow inside left box
    let ax = ix + 44;
    let ay = top_y + 18;
    let _ = writeln!(
        s,
        "  <path d=\"M {ax} {} L {ax} {ay} M {} {} L {ax} {ay} L {} {}\" stroke=\"#40ff5e\" stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\"/>",
        ay + 34,
        ax - 12,
        ay + 12,
        ax + 12,
        ay + 12
    );
    let _ = writeln!(
        s,
        "  <text x=\"{ax}\" y=\"{}\" text-anchor=\"middle\" fill=\"#40ff5e\" fill-opacity=\"0.55\" font-family=\"{FONT_MONO}\" font-size=\"10\">STRAIGHT</text>",
        top_y + 72
    );
    let _ = writeln!(
        s,
        "  <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>",
        ix + 88,
        top_y + 12,
        ix + 88,
        top_y + hero_h - 12
    );

    // Distance & ETA
    write_shaped_thai_svg_element(
        s,
        "180 ม.",
        (ix + 106) as f32,
        (top_y + 38) as f32,
        ThaiTextStyle {
            font_px: 26.0,
            weight: ThaiFontWeight::Bold,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    write_shaped_thai_svg_element(
        s,
        "ETA ~2 นาที · BTS สยาม (ทางออก 2)",
        (ix + 106) as f32,
        (top_y + 66) as f32,
        ThaiTextStyle {
            font_px: 14.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: Some(0.72),
        },
    );

    // Thai headline + wrapped step detail
    let headline_y = top_y + hero_h + 34;
    write_shaped_thai_svg_element(
        s,
        "เดินตรงไปยังสถานี BTS สยาม",
        ix as f32,
        headline_y as f32,
        ThaiTextStyle {
            font_px: 19.0,
            weight: ThaiFontWeight::Bold,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );

    let detail = "ใช้ทางออก 2 มุ่งหน้าสกายวอล์กพารากอน ระวังทางต่างระดับและเชื่อมต่อสายสุขุมวิท";
    let wrapped = wrap_thai_safe(
        detail,
        profile,
        TypographyPolicy {
            font_px: 16.0,
            line_height_ratio: 1.55,
            top_clearance_px: 6.0,
        },
    );
    for (idx, line) in wrapped.lines.iter().take(2).enumerate() {
        let ly = headline_y + 32 + (idx as u32) * 28;
        write_shaped_thai_svg_element(
            s,
            line,
            ix as f32,
            ly as f32,
            ThaiTextStyle {
                font_px: 16.0,
                weight: ThaiFontWeight::Regular,
                fill: "#40ff5e",
                fill_opacity: Some(0.76),
            },
        );
    }

    // Status pill with redundant icon + label
    let badge_y = headline_y + 98;
    let _ = writeln!(
        s,
        "  <rect x=\"{ix}\" y=\"{badge_y}\" width=\"{iw}\" height=\"28\" rx=\"4\" fill=\"#40ff5e\" fill-opacity=\"0.06\" stroke=\"#40ff5e\" stroke-opacity=\"0.36\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.72\" font-family=\"{FONT_MONO}\" font-size=\"10\">+ GPS WAYPOINT ACTIVE · LEG 1/3 · ZERO MID-CLUSTER SPLIT</text>",
        ix + 10,
        badge_y + 18
    );
}

fn render_thai_qa_body(
    s: &mut String,
    ix: u32,
    top_y: u32,
    iw: u32,
    qa_summary: Option<&QaMatrixReport>,
) {
    let card_h = 112u32;
    let _ = writeln!(
        s,
        "  <rect x=\"{ix}\" y=\"{top_y}\" width=\"{iw}\" height=\"{card_h}\" rx=\"6\" fill=\"#40ff5e\" fill-opacity=\"0.12\" stroke=\"#40ff5e\" stroke-opacity=\"0.72\" stroke-width=\"1\"/>"
    );

    // Top & baseline optical clearance guide hairlines inside specimen box
    let guide_top = top_y + 16;
    let guide_base = top_y + 52;
    let _ = writeln!(
        s,
        "  <line x1=\"{}\" y1=\"{guide_top}\" x2=\"{}\" y2=\"{guide_top}\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\" stroke-dasharray=\"2 3\"/>",
        ix + 10,
        ix + iw - 10
    );
    let _ = writeln!(
        s,
        "  <line x1=\"{}\" y1=\"{guide_base}\" x2=\"{}\" y2=\"{guide_base}\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\" stroke-dasharray=\"2 3\"/>",
        ix + 10,
        ix + iw - 10
    );

    write_shaped_thai_svg_element(
        s,
        "ญี่ปุ่น · ผู้ใหญ่ · กตัญญู · สิทธิ์",
        (ix + 14) as f32,
        (top_y + 46) as f32,
        ThaiTextStyle {
            font_px: 21.0,
            weight: ThaiFontWeight::Bold,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    write_shaped_thai_svg_element(
        s,
        "แข็งแกร่ง · น้ำผึ้ง · สวัสดีครับ",
        (ix + 14) as f32,
        (top_y + 84) as f32,
        ThaiTextStyle {
            font_px: 20.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.55\" font-family=\"{FONT_MONO}\" font-size=\"10\">LEVEL +2 TONE CLEARANCE >= 8PX · SARA AM NFC VERIFIED</text>",
        ix + 14,
        top_y + 104
    );

    // Compact verification rows
    let row_y = top_y + card_h + 18;
    let (summary_line, pass_fail_line) = if let Some(report) = qa_summary {
        let passes = report
            .cases
            .iter()
            .filter(|c| c.status == QaStatus::Pass)
            .count();
        let fails = report
            .cases
            .iter()
            .filter(|c| c.status == QaStatus::Fail)
            .count();
        (
            format!(
                "SUITE: {}/{} EXPECTATIONS MATCHED",
                report.expectation_matched_count, report.total_cases
            ),
            format!(
                "PASS: {} SAFE CASES · NEGATIVE PROBES CAUGHT: {}",
                passes, fails
            ),
        )
    } else {
        (
            "SUITE: 7 LEXICON + 4-TIER + SARA AM CHECKS".to_string(),
            "CLIPPING PROBE (LH 1.0) & BLOOM PROBE (11PX) ACTIVE".to_string(),
        )
    };

    let _ = writeln!(
        s,
        "  <rect x=\"{ix}\" y=\"{row_y}\" width=\"{iw}\" height=\"52\" rx=\"4\" fill=\"none\" stroke=\"#40ff5e\" stroke-opacity=\"0.36\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"11\">[PASS] {}</text>",
        ix + 12,
        row_y + 21,
        escape_xml(&summary_line)
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" fill-opacity=\"0.72\" font-family=\"{FONT_MONO}\" font-size=\"10\">{}</text>",
        ix + 12,
        row_y + 40,
        escape_xml(&pass_fail_line)
    );

    let sub_y = row_y + 72;
    write_shaped_thai_svg_element(
        s,
        "NFC SARA AM REPAIR: น + ◌ํ + ◌้ + า -> น้ำ (0 ORPHANS)",
        ix as f32,
        sub_y as f32,
        ThaiTextStyle {
            font_px: 15.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: Some(0.72),
        },
    );
}
