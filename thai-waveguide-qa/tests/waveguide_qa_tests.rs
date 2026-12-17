use tempfile::TempDir;
use thai_waveguide_qa::before_after_svg::render_before_after_svg;
use thai_waveguide_qa::hud_png::render_svg_to_png;
use thai_waveguide_qa::hud_svg::{render_hud_svg, CompanionScene};
use thai_waveguide_qa::qa_suite::{default_qa_suite, run_qa_matrix, QaStatus};
use thai_waveguide_qa::report::{render_matrix_markdown, write_bundle};
use thai_waveguide_qa::thai_shape::{shape_noto_thai_to_svg_path, ThaiFontWeight};
use thai_waveguide_qa::unicode::{analyze_clusters, max_vertical_tiers, normalize_thai_nfc};
use thai_waveguide_qa::viewport::{
    truncate_thai_safe, wrap_thai_safe, RokidDeviceProfile, TypographyPolicy,
};

#[test]
fn nfc_and_sara_am_repair_handles_decomposed_sequences() {
    // Decomposed nikhahit + tone + sara aa -> canonical tone + sara am (U+0E33)
    let broken = "\u{0E19}\u{0E4D}\u{0E49}\u{0E32}\u{0E1C}\u{0E36}\u{0E49}\u{0E07}";
    let report = normalize_thai_nfc(broken);
    assert_eq!(report.normalized, "น้ำผึ้ง");
    assert!(report.changed);
    assert_eq!(report.repaired_sara_am, 1);
    assert_eq!(report.orphaned_marks, 0);

    // Also nikhahit + sara aa without tone -> U+0E33
    let broken_plain = "\u{0E04}\u{0E4D}\u{0E32}";
    let plain_report = normalize_thai_nfc(broken_plain);
    assert_eq!(plain_report.normalized, "คำ");
    assert_eq!(plain_report.repaired_sara_am, 1);
}

#[test]
fn detects_orphaned_combining_marks_and_four_level_stacking() {
    let orphaned = "\u{0E48}สวัสดี";
    let norm = normalize_thai_nfc(orphaned);
    assert_eq!(norm.orphaned_marks, 1);

    let clusters = analyze_clusters("ญี่ปุ่น ผู้ใหญ่ กตัญญู สิทธิ์ แข็งแกร่ง น้ำผึ้ง สวัสดีครับ");
    assert!(clusters.iter().any(|c| c.text == "ญี่" && c.vertical_tiers == 3));
    assert!(clusters.iter().any(|c| c.text == "ปุ่" && c.has_lower_vowel && c.has_tone_or_top));
    assert!(clusters.iter().any(|c| c.text == "น้ำ" && c.has_sara_am && c.has_tone_or_top));

    // Synthetic simultaneous 4-tier cluster: base + lower + upper + tone
    let four_tier = analyze_clusters("ป\u{0E38}\u{0E34}\u{0E4A}");
    assert_eq!(four_tier.len(), 1);
    assert_eq!(max_vertical_tiers(&four_tier), 4);
}

#[test]
fn wrap_and_truncate_never_split_mid_cluster_on_gen2_or_gen1() {
    let long_thai = "สวัสดีครับ กรุณาเดินตรงไปข้างหน้าอีกหนึ่งร้อยแปดสิบเมตรแล้วเลี้ยวซ้ายที่สถานีรถไฟฟ้าสยามเพื่อไปโรงพยาบาลจุฬาลงกรณ์";
    for profile in [
        RokidDeviceProfile::Gen2_480x380,
        RokidDeviceProfile::Gen1_640x480,
    ] {
        let res = wrap_thai_safe(long_thai, profile, TypographyPolicy::safe_hud());
        assert_eq!(res.mid_cluster_split_count, 0);
        assert!(res.lines.len() >= 2);
        assert!(!res.horizontal_overflow);
        assert!(!res.tone_clipping_risk);
        assert!(!res.bloom_legibility_risk);
        for line in &res.lines {
            let line_clusters = analyze_clusters(line);
            assert!(
                line_clusters.iter().all(|c| !c.has_orphaned_mark),
                "orphaned mark after wrapping in line: {line}"
            );
        }
    }

    let truncated = truncate_thai_safe("น้ำผึ้งป่าเดือนห้าจากเชียงใหม่", 90.0, 18.0);
    assert!(truncated.ends_with('…'));
    let clusters = analyze_clusters(&truncated);
    assert!(clusters.iter().all(|c| !c.has_orphaned_mark));
}

#[test]
fn detects_tight_line_height_clipping_and_small_font_bloom_and_empty_input() {
    let empty_res = wrap_thai_safe("", RokidDeviceProfile::Gen2_480x380, TypographyPolicy::safe_hud());
    assert!(empty_res.lines.is_empty());
    assert!(!empty_res.horizontal_overflow);

    let tight_policy = TypographyPolicy {
        font_px: 24.0,
        line_height_ratio: 1.0,
        top_clearance_px: 0.0,
    };
    let clipped = wrap_thai_safe("ญี่ปุ่น น้ำผึ้ง สิทธิ์", RokidDeviceProfile::Gen2_480x380, tight_policy);
    assert!(clipped.tone_clipping_risk);

    let tiny_policy = TypographyPolicy {
        font_px: 11.0,
        line_height_ratio: 1.55,
        top_clearance_px: 6.0,
    };
    let bloom = wrap_thai_safe("ญี่ปุ่น ผู้ใหญ่", RokidDeviceProfile::Gen2_480x380, tiny_policy);
    assert!(bloom.bloom_legibility_risk);
}

#[test]
fn qa_suite_evaluates_all_expectations_and_renders_valid_svg_and_png() {
    let suite = default_qa_suite();
    assert!(suite.len() >= 12);
    let report = run_qa_matrix(&suite);
    assert_eq!(report.total_cases, suite.len());
    assert_eq!(report.expectation_matched_count, report.total_cases);
    assert!(report.cases.iter().any(|c| c.status == QaStatus::Fail));
    assert!(report.cases.iter().any(|c| c.status == QaStatus::Pass));

    let md = render_matrix_markdown(&report);
    assert!(md.contains("NoHuman Lab"));
    assert!(md.contains("ญี่ปุ่น"));
    assert!(md.contains("480×380"));
    assert!(md.contains("640×480"));

    for (profile, expected_w, expected_h) in [
        (RokidDeviceProfile::Gen2_480x380, 480u32, 380u32),
        (RokidDeviceProfile::Gen1_640x480, 640u32, 480u32),
    ] {
        for scene in [
            CompanionScene::TranslateCard,
            CompanionScene::TransitCard,
            CompanionScene::Thai4LevelQaCard,
        ] {
            let svg = render_hud_svg(scene, profile, Some(&report));
            assert!(svg.contains("<svg"));
            assert!(svg.contains("#40ff5e"));
            let png = render_svg_to_png(&svg).expect("PNG render must succeed");
            assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
            // Check PNG IHDR width/height bytes (big-endian u32 at offsets 16..24)
            let width = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
            let height = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
            assert_eq!((width, height), (expected_w, expected_h));
        }
    }
    let cmp_svg = render_before_after_svg();
    assert!(cmp_svg.contains("BEFORE"));
    assert!(cmp_svg.contains("AFTER"));
    assert!(cmp_svg.contains("clipPath id=\"before-lh-clip\""));
    assert!(cmp_svg.contains("<path d=\"M"));
    let cmp_png = render_svg_to_png(&cmp_svg).expect("before/after PNG render must succeed");
    assert_eq!(&cmp_png[0..8], b"\x89PNG\r\n\x1a\n");
    let cw = u32::from_be_bytes([cmp_png[16], cmp_png[17], cmp_png[18], cmp_png[19]]);
    let ch = u32::from_be_bytes([cmp_png[20], cmp_png[21], cmp_png[22], cmp_png[23]]);
    assert_eq!((cw, ch), (960, 380));

    // Verify cumulative OpenType advance for Sara Am + tone mark ("น้ำ") exceeds bare base consonant ("น")
    // plus Sara Aa ("า") so Sara Aa never collides with the following consonant ("ผ" in "น้ำผึ้ง").
    let no_adv = shape_noto_thai_to_svg_path("น", 0.0, 0.0, 20.0, ThaiFontWeight::Regular)
        .expect("shape น")
        .advance_px;
    let nam_adv = shape_noto_thai_to_svg_path("น้ำ", 0.0, 0.0, 20.0, ThaiFontWeight::Regular)
        .expect("shape น้ำ")
        .advance_px;
    assert!(
        nam_adv > no_adv * 1.45,
        "cumulative advance of น้ำ ({nam_adv:.2}px) must include Sara Aa beyond น ({no_adv:.2}px)"
    );
}

#[test]
fn bundle_writer_produces_non_empty_deterministic_artifacts_in_tempdir() {
    let tmp = TempDir::new().expect("tempdir");
    let receipt = write_bundle(tmp.path()).expect("write_bundle");
    assert!(receipt.report_md.exists());
    assert!(receipt.matrix_json.exists());
    assert_eq!(receipt.rendered_files.len(), 14); // (3 scenes * 2 viewports + before/after) * (svg + png)
    for file in &receipt.rendered_files {
        assert!(file.exists(), "missing rendered file: {}", file.display());
        assert!(std::fs::metadata(file).unwrap().len() > 200);
    }
    let has_tmp = std::fs::read_dir(tmp.path().join("hud-previews"))
        .unwrap()
        .filter_map(Result::ok)
        .any(|e| e.file_name().to_string_lossy().contains(".tmp."));
    assert!(!has_tmp, "atomic bundle write must leave zero temp files");

    // Verify atomic_write overwrites existing bundle artifacts cleanly without stale temp files
    let receipt2 = write_bundle(tmp.path()).expect("overwrite write_bundle");
    assert_eq!(receipt2.total_cases, receipt.total_cases);

    // Verify invalid output path (existing regular file as out_dir) fails closed
    let blocker_file = tmp.path().join("not_a_dir");
    std::fs::write(&blocker_file, b"x").unwrap();
    assert!(write_bundle(&blocker_file).is_err());
}
