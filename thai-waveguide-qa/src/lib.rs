#![forbid(unsafe_code)]

//! Rokid Thai AR Waveguide QA Suite (`NoHuman Lab`).

pub mod before_after_svg;
pub mod hud_png;
pub mod hud_svg;
pub mod qa_suite;
pub mod report;
pub mod thai_shape;
pub mod unicode;
pub mod viewport;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum QaError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("SVG parse error: {0}")]
    SvgParse(String),
    #[error("PNG render error: {0}")]
    PngRender(String),
}

pub const CORE_CLI_USAGE: &str = "thai-waveguide-qa (NoHuman Lab · https://nohumanlab.com)
USAGE:
  thai-waveguide-qa qa [--json]
  thai-waveguide-qa inspect <thai_text>
  thai-waveguide-qa bundle --out <dir>";

/// Executes shared `qa`, `inspect`, or `bundle` CLI subcommands, returning `Some(exit_code)`
/// when handled or `None` when the caller should inspect extended subcommands / print usage.
pub fn dispatch_core_cli(args: &[String], extra_usage: Option<&str>) -> Option<i32> {
    let subcmd = args.first()?.as_str();
    let print_help = || {
        eprintln!("{CORE_CLI_USAGE}");
        if let Some(extra) = extra_usage {
            eprintln!("{extra}");
        }
        eprintln!("EXIT CODES: 0 = pass, 1 = QA/runtime failure, 2 = invalid CLI usage");
    };
    match subcmd {
        "qa" => {
            let as_json = args.iter().any(|a| a == "--json");
            let report = qa_suite::run_qa_matrix(&qa_suite::default_qa_suite());
            if as_json {
                match serde_json::to_string_pretty(&report) {
                    Ok(txt) => println!("{txt}"),
                    Err(e) => {
                        eprintln!("JSON error: {e}");
                        return Some(1);
                    }
                }
            } else {
                println!("{}", report::render_matrix_markdown(&report));
            }
            Some(i32::from(report.expectation_matched_count != report.total_cases))
        }
        "inspect" => {
            if args.len() < 2 {
                print_help();
                return Some(2);
            }
            let norm = unicode::normalize_thai_nfc(&args[1]);
            let clusters = unicode::analyze_clusters(&norm.normalized);
            let wrap = viewport::wrap_thai_safe(
                &norm.normalized,
                viewport::RokidDeviceProfile::Gen2_480x380,
                viewport::TypographyPolicy::safe_hud(),
            );
            let payload = serde_json::json!({
                "normalization": norm,
                "cluster_count": clusters.len(),
                "max_vertical_tiers": unicode::max_vertical_tiers(&clusters),
                "clusters": clusters,
                "gen2_wrap": wrap
            });
            match serde_json::to_string_pretty(&payload) {
                Ok(txt) => println!("{txt}"),
                Err(e) => {
                    eprintln!("JSON error: {e}");
                    return Some(1);
                }
            }
            Some(0)
        }
        "bundle" => {
            let out_idx = args.iter().position(|a| a == "--out");
            let Some(out_dir) = out_idx.and_then(|i| args.get(i + 1)) else {
                eprintln!("missing --out <dir>");
                print_help();
                return Some(2);
            };
            match report::write_bundle(std::path::Path::new(out_dir)) {
                Ok(receipt) => match serde_json::to_string_pretty(&receipt) {
                    Ok(txt) => println!("{txt}"),
                    Err(e) => {
                        eprintln!("JSON error: {e}");
                        return Some(1);
                    }
                },
                Err(e) => {
                    eprintln!("bundle error: {e}");
                    return Some(1);
                }
            }
            Some(0)
        }
        _ => None,
    }
}
