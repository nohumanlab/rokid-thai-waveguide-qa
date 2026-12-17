use crate::before_after_svg::render_before_after_svg;
use crate::hud_png::render_svg_to_png;
use crate::hud_svg::{render_hud_svg, CompanionScene};
use crate::qa_suite::{default_qa_suite, run_qa_matrix, QaMatrixReport, QaStatus};
use crate::viewport::RokidDeviceProfile;
use crate::QaError;
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleReceipt {
    pub output_dir: PathBuf,
    pub report_md: PathBuf,
    pub matrix_json: PathBuf,
    pub rendered_files: Vec<PathBuf>,
    pub total_cases: usize,
    pub expectation_matched_count: usize,
}

pub fn render_matrix_markdown(report: &QaMatrixReport) -> String {
    let mut md = String::with_capacity(4096);
    let _ = writeln!(md, "# Rokid Thai 4-Level Waveguide QA Matrix");
    let _ = writeln!(md);
    let _ = writeln!(
        md,
        "- **Organization:** {} (`{}`)",
        report.organization, report.website
    );
    let _ = writeln!(md, "- **Project:** {}", report.project);
    let _ = writeln!(
        md,
        "- **Target Viewports:** Rokid Glasses Gen 1 (`640×480` panel · `480×352` AIUI safe), Rokid Glasses 2 (`480×380` waveguide · `480×352` AIUI safe), Rokid Color (`480×352`)"
    );
    let _ = writeln!(
        md,
        "- **Summary:** `{}/{}` expectations matched (`PASS: {}`, `WARN: {}`, `FAIL probes caught: {}`)",
        report.expectation_matched_count,
        report.total_cases,
        report.pass_count,
        report.warn_count,
        report.fail_count
    );
    let _ = writeln!(md);
    let _ = writeln!(
        md,
        "| ID | Label | Viewport | Status | Tiers | Max Width (px) | Mid-Splits | Clip Risk | Bloom Risk | Issues |"
    );
    let _ = writeln!(
        md,
        "| --- | --- | --- | --- | ---: | ---: | ---: | --- | --- | --- |"
    );

    for case in &report.cases {
        let status_label = match case.status {
            QaStatus::Pass => "PASS",
            QaStatus::Warn => "WARN",
            QaStatus::Fail => "FAIL (CAUGHT)",
        };
        let issue_codes = if case.wrap.issues.is_empty() {
            "none".to_string()
        } else {
            case.wrap
                .issues
                .iter()
                .map(|i| i.code.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(
            md,
            "| `{}` | {} | `{}` | **{}** | {} | {:.1} | {} | {} | {} | {} |",
            case.id,
            case.label,
            case.profile_id,
            status_label,
            case.wrap.max_vertical_tiers,
            case.wrap.max_line_width_px,
            case.wrap.mid_cluster_split_count,
            case.wrap.tone_clipping_risk,
            case.wrap.bloom_legibility_risk,
            issue_codes
        );
    }

    md
}

use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};

static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn sync_parent_dir(path: &Path) {
    if let Some(parent) = path.parent()
        && let Ok(dir) = fs::File::open(parent)
    {
        let _ = dir.sync_all();
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), QaError> {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("artifact");
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = path.with_file_name(format!(".{file_name}.tmp.{}.{seq}", std::process::id()));
    let write_res = (|| -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        // `std::fs::rename` replaces an existing destination on both Unix (`rename(2)`) and Windows (`ReplaceIfExists`).
        fs::rename(&tmp_path, path)?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err.into());
    }
    sync_parent_dir(path);
    Ok(())
}

pub fn write_bundle(out_dir: &Path) -> Result<BundleReceipt, QaError> {
    fs::create_dir_all(out_dir)?;
    let previews_dir = out_dir.join("hud-previews");
    fs::create_dir_all(&previews_dir)?;

    let suite = default_qa_suite();
    let report = run_qa_matrix(&suite);

    let report_md_path = out_dir.join("thai-waveguide-qa-report.md");
    let matrix_json_path = out_dir.join("thai-waveguide-qa-matrix.json");

    atomic_write(&report_md_path, render_matrix_markdown(&report).as_bytes())?;
    atomic_write(&matrix_json_path, &serde_json::to_vec_pretty(&report)?)?;

    let mut rendered_files = Vec::new();
    for (profile, vp_slug) in [
        (RokidDeviceProfile::Gen2_480x380, "gen2_480x380"),
        (RokidDeviceProfile::Gen1_640x480, "gen1_640x480"),
    ] {
        for scene in [
            CompanionScene::TranslateCard,
            CompanionScene::TransitCard,
            CompanionScene::Thai4LevelQaCard,
        ] {
            let base = format!("hud_{}_{}", vp_slug, scene.slug());
            let svg = render_hud_svg(scene, profile, Some(&report));
            let png = render_svg_to_png(&svg)?;

            let svg_path = previews_dir.join(format!("{base}.svg"));
            let png_path = previews_dir.join(format!("{base}.png"));
            atomic_write(&svg_path, svg.as_bytes())?;
            atomic_write(&png_path, &png)?;

            rendered_files.push(svg_path);
            rendered_files.push(png_path);
        }
    }

    let cmp_svg = render_before_after_svg();
    let cmp_png = render_svg_to_png(&cmp_svg)?;
    let cmp_svg_path = previews_dir.join("hud_before_after_thai_clipping.svg");
    let cmp_png_path = previews_dir.join("hud_before_after_thai_clipping.png");
    atomic_write(&cmp_svg_path, cmp_svg.as_bytes())?;
    atomic_write(&cmp_png_path, &cmp_png)?;
    rendered_files.push(cmp_svg_path);
    rendered_files.push(cmp_png_path);

    Ok(BundleReceipt {
        output_dir: out_dir.to_path_buf(),
        report_md: report_md_path,
        matrix_json: matrix_json_path,
        rendered_files,
        total_cases: report.total_cases,
        expectation_matched_count: report.expectation_matched_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_overwrites_cleanly_and_cleans_temp_on_error() {
        let tmp = tempfile::TempDir::new().expect("tempdir");
        let target = tmp.path().join("sample.txt");

        atomic_write(&target, b"first").expect("initial atomic_write");
        assert_eq!(fs::read(&target).unwrap(), b"first");

        atomic_write(&target, b"second").expect("overwrite atomic_write");
        assert_eq!(fs::read(&target).unwrap(), b"second");

        // Error path: missing parent directory fails cleanly and leaves no temp artifacts.
        let bad_target = tmp.path().join("nonexistent_dir").join("file.txt");
        assert!(atomic_write(&bad_target, b"fail").is_err());

        // Error path: target is an existing directory -> rename fails and cleans temp file.
        let dir_target = tmp.path().join("sub_dir");
        fs::create_dir(&dir_target).unwrap();
        assert!(atomic_write(&dir_target, b"fail").is_err());
        let has_tmp = fs::read_dir(tmp.path())
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().contains(".tmp."));
        assert!(!has_tmp, "failed atomic_write must clean temp file");
    }
}
