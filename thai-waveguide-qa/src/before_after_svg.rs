use crate::hud_svg::FONT_MONO;
use crate::thai_shape::{write_shaped_thai_svg_element, ThaiFontWeight, ThaiTextStyle};
use std::fmt::Write;

/// Render a 960×380 monochrome-green (`#40FF5E` on `#000000`) side-by-side comparison card
/// contrasting Rokid starter `24px/24px` (`line-height 1.0–1.15`) Thai Level +2 clipping
/// and mid-cluster splits against bundled `NotoSansThai` + `line-height 1.55` + `Intl.Segmenter`
/// + NFC Sara Am repair.
pub fn render_before_after_svg() -> String {
    let w = 960u32;
    let h = 380u32;
    let mut s = String::with_capacity(16384);
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"
    );
    let _ = writeln!(s, "  <rect width=\"{w}\" height=\"{h}\" fill=\"#000000\"/>");
    let _ = writeln!(
        s,
        "  <rect x=\"1\" y=\"1\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>",
        w - 2,
        h - 2
    );

    // Clip region demonstrating starter 24px/24px top-edge Level +2 tone mark clipping
    let _ = writeln!(s, "  <defs>");
    let _ = writeln!(
        s,
        "    <clipPath id=\"before-lh-clip\"><rect x=\"28\" y=\"103\" width=\"424\" height=\"46\"/></clipPath>"
    );
    let _ = writeln!(s, "  </defs>");

    // Header
    let _ = writeln!(
        s,
        "  <text x=\"18\" y=\"25\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"11\" font-weight=\"700\">NOHUMAN LAB · THAI WAVEGUIDE OPTICAL PROOF (BEFORE vs AFTER)</text>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"942\" y=\"25\" text-anchor=\"end\" fill=\"#40ff5e\" fill-opacity=\"0.60\" font-family=\"{FONT_MONO}\" font-size=\"10\">ROKID 480x352 SAFE · MONOCHROME #40FF5E</text>"
    );
    let _ = writeln!(
        s,
        "  <line x1=\"18\" y1=\"36\" x2=\"942\" y2=\"36\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>"
    );

    // Left Panel: BEFORE (Starter 24px/24px, lh 1.0-1.15)
    let lx = 18u32;
    let pw = 452u32;
    let py = 46u32;
    let ph = 294u32;
    let _ = writeln!(
        s,
        "  <rect x=\"{lx}\" y=\"{py}\" width=\"{pw}\" height=\"{ph}\" rx=\"6\" fill=\"#40ff5e\" fill-opacity=\"0.04\" stroke=\"#40ff5e\" stroke-opacity=\"0.42\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"4\" fill=\"#40ff5e\" fill-opacity=\"0.12\" stroke=\"#40ff5e\" stroke-opacity=\"0.48\" stroke-width=\"1\"/>",
        lx + 12,
        py + 10,
        pw - 24
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"10\" font-weight=\"700\">[BEFORE] STARTER 24PX / LH 1.0-1.15 (NO THAI GUARDRAILS)</text>",
        lx + 22,
        py + 26
    );

    // Clipped specimen box on LEFT
    let _ = writeln!(
        s,
        "  <rect x=\"28\" y=\"96\" width=\"432\" height=\"76\" rx=\"4\" fill=\"#000000\" stroke=\"#40ff5e\" stroke-opacity=\"0.30\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <line x1=\"32\" y1=\"103\" x2=\"456\" y2=\"103\" stroke=\"#40ff5e\" stroke-opacity=\"0.72\" stroke-width=\"1\" stroke-dasharray=\"3 3\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"452\" y=\"93\" text-anchor=\"end\" fill=\"#40ff5e\" fill-opacity=\"0.65\" font-family=\"{FONT_MONO}\" font-size=\"9\">CLIP LINE (LH 1.0 TOP CUTOFF)</text>"
    );
    let _ = writeln!(s, "  <g clip-path=\"url(#before-lh-clip)\">");
    // Baseline at y=119 with 24px font puts Level +2 tone marks above y=103, slicing them cleanly.
    write_shaped_thai_svg_element(
        &mut s,
        "ญี่ปุ่น · น้ำผึ้ง · สิทธิ์",
        38.0,
        119.0,
        ThaiTextStyle {
            font_px: 24.0,
            weight: ThaiFontWeight::Bold,
            fill: "#40ff5e",
            fill_opacity: Some(0.88),
        },
    );
    // Second line at y=141 (22px below) collides tightly with lower vowels above.
    write_shaped_thai_svg_element(
        &mut s,
        "ผู้ใหญ่ · กตัญญู · แข็งแกร่ง",
        38.0,
        141.0,
        ThaiTextStyle {
            font_px: 24.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: Some(0.82),
        },
    );
    let _ = writeln!(s, "  </g>");
    let _ = writeln!(
        s,
        "  <text x=\"34\" y=\"164\" fill=\"#40ff5e\" fill-opacity=\"0.65\" font-family=\"{FONT_MONO}\" font-size=\"9\">FAIL: LEVEL +2 TONE MARKS CLIPPED · INTER-TIER COLLISION</text>"
    );

    // Naive wrap / split box on LEFT
    let _ = writeln!(
        s,
        "  <rect x=\"28\" y=\"184\" width=\"432\" height=\"104\" rx=\"4\" fill=\"#000000\" stroke=\"#40ff5e\" stroke-opacity=\"0.30\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"38\" y=\"201\" fill=\"#40ff5e\" fill-opacity=\"0.58\" font-family=\"{FONT_MONO}\" font-size=\"9\">NAIVE CHAR SLICE (NO word-break / NO NFC REPAIR):</text>"
    );
    write_shaped_thai_svg_element(
        &mut s,
        "เดินตรงไปยังสถานี BTS สย",
        38.0,
        227.0,
        ThaiTextStyle {
            font_px: 17.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: Some(0.85),
        },
    );
    write_shaped_thai_svg_element(
        &mut s,
        "าม · น + ◌ํ + ◌้ + าผึ้ง  [SPLIT!]",
        38.0,
        251.0,
        ThaiTextStyle {
            font_px: 17.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: Some(0.85),
        },
    );
    let _ = writeln!(
        s,
        "  <text x=\"38\" y=\"276\" fill=\"#40ff5e\" fill-opacity=\"0.65\" font-family=\"{FONT_MONO}\" font-size=\"9\">FAIL: MID-CLUSTER BREAK + DECOMPOSED SARA AM ORPHAN</text>"
    );

    // Left bottom pill
    let _ = writeln!(
        s,
        "  <rect x=\"28\" y=\"300\" width=\"432\" height=\"28\" rx=\"4\" fill=\"#40ff5e\" fill-opacity=\"0.08\" stroke=\"#40ff5e\" stroke-opacity=\"0.36\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"38\" y=\"318\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"10\">[FAIL] TONE CLIPPING · MID-CLUSTER SPLIT · zh-CN FALLBACK</text>"
    );

    // Right Panel: AFTER (NotoSansThai + LH 1.55 + Intl.Segmenter + NFC)
    let rx = 490u32;
    let _ = writeln!(
        s,
        "  <rect x=\"{rx}\" y=\"{py}\" width=\"{pw}\" height=\"{ph}\" rx=\"6\" fill=\"#40ff5e\" fill-opacity=\"0.08\" stroke=\"#40ff5e\" stroke-opacity=\"0.78\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"4\" fill=\"#40ff5e\" fill-opacity=\"0.18\" stroke=\"#40ff5e\" stroke-opacity=\"0.78\" stroke-width=\"1\"/>",
        rx + 12,
        py + 10,
        pw - 24
    );
    let _ = writeln!(
        s,
        "  <text x=\"{}\" y=\"{}\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"10\" font-weight=\"700\">[AFTER] NOTO SANS THAI · LH 1.55 · NFC + Intl.Segmenter</text>",
        rx + 22,
        py + 26
    );

    // Clean specimen box on RIGHT
    let _ = writeln!(
        s,
        "  <rect x=\"500\" y=\"96\" width=\"432\" height=\"76\" rx=\"4\" fill=\"#000000\" stroke=\"#40ff5e\" stroke-opacity=\"0.55\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <line x1=\"504\" y1=\"101\" x2=\"928\" y2=\"101\" stroke=\"#40ff5e\" stroke-opacity=\"0.35\" stroke-width=\"1\" stroke-dasharray=\"2 3\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"924\" y=\"93\" text-anchor=\"end\" fill=\"#40ff5e\" fill-opacity=\"0.72\" font-family=\"{FONT_MONO}\" font-size=\"9\">CLEARANCE &gt;= 8PX (0 CLIPS)</text>"
    );
    write_shaped_thai_svg_element(
        &mut s,
        "ญี่ปุ่น · น้ำผึ้ง · สิทธิ์",
        510.0,
        124.0,
        ThaiTextStyle {
            font_px: 19.0,
            weight: ThaiFontWeight::Bold,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    write_shaped_thai_svg_element(
        &mut s,
        "ผู้ใหญ่ · กตัญญู · แข็งแกร่ง",
        510.0,
        153.0,
        ThaiTextStyle {
            font_px: 19.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    let _ = writeln!(
        s,
        "  <text x=\"506\" y=\"167\" fill=\"#40ff5e\" fill-opacity=\"0.68\" font-family=\"{FONT_MONO}\" font-size=\"9\">PASS: ALL 4 TIERS CRISP · CLEARANCE &gt;= 8PX · ZERO OVERLAP</text>"
    );

    // Clean wrap / NFC Sara Am box on RIGHT
    let _ = writeln!(
        s,
        "  <rect x=\"500\" y=\"184\" width=\"432\" height=\"104\" rx=\"4\" fill=\"#000000\" stroke=\"#40ff5e\" stroke-opacity=\"0.55\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"510\" y=\"201\" fill=\"#40ff5e\" fill-opacity=\"0.65\" font-family=\"{FONT_MONO}\" font-size=\"9\">GRAPHEME WRAP (Intl.Segmenter + NFC SARA AM REPAIR):</text>"
    );
    write_shaped_thai_svg_element(
        &mut s,
        "เดินตรงไปยังสถานี BTS สยาม",
        510.0,
        227.0,
        ThaiTextStyle {
            font_px: 17.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    write_shaped_thai_svg_element(
        &mut s,
        "น้ำผึ้ง · สวัสดีครับ  (0 SPLITS)",
        510.0,
        254.0,
        ThaiTextStyle {
            font_px: 17.0,
            weight: ThaiFontWeight::Regular,
            fill: "#40ff5e",
            fill_opacity: None,
        },
    );
    let _ = writeln!(
        s,
        "  <text x=\"510\" y=\"276\" fill=\"#40ff5e\" fill-opacity=\"0.72\" font-family=\"{FONT_MONO}\" font-size=\"9\">PASS: CLEAN CLUSTER WRAP · CANONICAL SARA AM (U+0E33)</text>"
    );

    // Right bottom pill
    let _ = writeln!(
        s,
        "  <rect x=\"500\" y=\"300\" width=\"432\" height=\"28\" rx=\"4\" fill=\"#40ff5e\" fill-opacity=\"0.14\" stroke=\"#40ff5e\" stroke-opacity=\"0.78\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"510\" y=\"318\" fill=\"#40ff5e\" font-family=\"{FONT_MONO}\" font-size=\"10\" font-weight=\"700\">[PASS] 0 CLIPS · 0 MID-SPLITS · 18/18 WAVEGUIDE QA MATCHED</text>"
    );

    // Footer
    let _ = writeln!(
        s,
        "  <line x1=\"18\" y1=\"350\" x2=\"942\" y2=\"350\" stroke=\"#40ff5e\" stroke-opacity=\"0.24\" stroke-width=\"1\"/>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"18\" y=\"367\" fill=\"#40ff5e\" fill-opacity=\"0.55\" font-family=\"{FONT_MONO}\" font-size=\"10\">github.com/nohumanlab/rokid-thai-waveguide-qa · nohumanlab.com</text>"
    );
    let _ = writeln!(
        s,
        "  <text x=\"942\" y=\"367\" text-anchor=\"end\" fill=\"#40ff5e\" fill-opacity=\"0.75\" font-family=\"{FONT_MONO}\" font-size=\"10\">HARFBUZZ OPENTYPE SHAPED · #40FF5E</text>"
    );
    let _ = writeln!(s, "</svg>");
    s
}
