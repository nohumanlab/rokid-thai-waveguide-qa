use crate::unicode::{
    analyze_clusters, is_thai_combining_mark, is_thai_consonant, max_vertical_tiers,
    normalize_thai_nfc, ThaiCluster,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RokidDeviceProfile {
    Gen1_640x480,
    Gen2_480x380,
    RokidColor480x352,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewportSpec {
    pub profile: RokidDeviceProfile,
    pub id: &'static str,
    pub label: &'static str,
    pub physical_width_px: u32,
    pub physical_height_px: u32,
    pub safe_width_px: u32,
    pub safe_height_px: u32,
    pub safe_inset_x_px: u32,
    pub safe_inset_y_px: u32,
    pub min_thai_font_px: f32,
    pub recommended_thai_font_px: f32,
    pub min_line_height_ratio: f32,
    pub monochrome_green: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TypographyPolicy {
    pub font_px: f32,
    pub line_height_ratio: f32,
    pub top_clearance_px: f32,
}

impl TypographyPolicy {
    pub fn safe_hud() -> Self {
        Self {
            font_px: 18.0,
            line_height_ratio: 1.55,
            top_clearance_px: 8.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrapIssue {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WrapResult {
    pub normalized_text: String,
    pub lines: Vec<String>,
    pub max_line_width_px: f32,
    pub total_height_px: f32,
    pub max_vertical_tiers: u8,
    pub mid_cluster_split_count: usize,
    pub tone_clipping_risk: bool,
    pub bloom_legibility_risk: bool,
    pub horizontal_overflow: bool,
    pub vertical_overflow: bool,
    pub issues: Vec<WrapIssue>,
}

impl RokidDeviceProfile {
    pub fn spec(self) -> ViewportSpec {
        match self {
            Self::Gen1_640x480 => ViewportSpec {
                profile: self,
                id: "rokid_glasses_gen1_640x480",
                label: "Rokid Glasses Gen 1 (640×480 Panel · 480×352 AIUI Safe Frame)",
                physical_width_px: 640,
                physical_height_px: 480,
                safe_width_px: 448,
                safe_height_px: 328,
                safe_inset_x_px: 96,
                safe_inset_y_px: 76,
                min_thai_font_px: 16.0,
                recommended_thai_font_px: 18.0,
                min_line_height_ratio: 1.45,
                monochrome_green: true,
            },
            Self::Gen2_480x380 => ViewportSpec {
                profile: self,
                id: "rokid_glasses_gen2_480x380",
                label: "Rokid Glasses 2 (480×380 Waveguide · 480×352 AIUI Safe Frame)",
                physical_width_px: 480,
                physical_height_px: 380,
                safe_width_px: 448,
                safe_height_px: 328,
                safe_inset_x_px: 16,
                safe_inset_y_px: 26,
                min_thai_font_px: 16.0,
                recommended_thai_font_px: 18.0,
                min_line_height_ratio: 1.45,
                monochrome_green: true,
            },
            Self::RokidColor480x352 => ViewportSpec {
                profile: self,
                id: "rokid_color_480x352",
                label: "Rokid Color (480×352 Full-Color Reference · 448px Content Width)",
                physical_width_px: 480,
                physical_height_px: 352,
                safe_width_px: 448,
                safe_height_px: 328,
                safe_inset_x_px: 16,
                safe_inset_y_px: 12,
                min_thai_font_px: 14.0,
                recommended_thai_font_px: 18.0,
                min_line_height_ratio: 1.45,
                monochrome_green: false,
            },
        }
    }
}

/// Curated Thai lexicon for deterministic word-boundary line wrapping on waveguides.
/// Ordered longest-match-first during segmentation.
const THAI_WRAP_LEXICON: &[&str] = &[
    "จุฬาลงกรณ์",
    "โรงพยาบาล",
    "หนึ่งร้อย",
    "แปดสิบ",
    "แข็งแกร่ง",
    "รถไฟฟ้า",
    "กตัญญู",
    "ข้างหน้า",
    "สวัสดี",
    "น้ำผึ้ง",
    "ผู้ใหญ่",
    "เลี้ยวซ้าย",
    "เลี้ยวขวา",
    "สุขุมวิท",
    "สกายวอล์ก",
    "พารากอน",
    "ทางออก",
    "เชียงใหม่",
    "กรุณา",
    "ญี่ปุ่น",
    "น้ำตาล",
    "ใบเสร็จ",
    "เปลี่ยนสาย",
    "อโศก",
    "สยาม",
    "สถานี",
    "เดินตรง",
    "ทางตรง",
    "สิทธิ์",
    "ครับ",
    "ค่ะ",
    "เมตร",
    "นาที",
    "หน่อย",
    "ขอทาง",
    "ไป",
    "ที่",
    "และ",
    "หรือ",
    "แล้ว",
    "เพื่อ",
    "จาก",
    "อีก",
    "ใน",
    "ของ",
    "กับ",
    "ได้",
    "ไม่",
    "มี",
    "เป็น",
    "ให้",
    "มา",
    "อยู่",
    "ใช้",
    "ทาง",
    "จุด",
    "ป่า",
    "เดือน",
    "ห้า",
];

fn is_thai_leading_vowel(ch: char) -> bool {
    matches!(ch, 'เ' | 'แ' | 'โ' | 'ใ' | 'ไ')
}

fn is_thai_trailing_non_starter(ch: char) -> bool {
    matches!(ch, 'ะ' | 'า' | 'ำ' | 'ๆ' | 'ฯ') || is_thai_combining_mark(ch)
}

/// Segment text into breakable tokens while strictly preserving every Thai cluster intact.
pub fn segment_thai_breakable_tokens(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }

    let clusters = analyze_clusters(text);
    let mut out = Vec::new();
    let mut idx = 0usize;

    while idx < clusters.len() {
        let cur = &clusters[idx];
        if cur.text == "\u{200B}" {
            idx += 1;
            continue;
        }
        if cur.text.chars().all(|c| c.is_whitespace()) {
            out.push(cur.text.clone());
            idx += 1;
            continue;
        }
        if !cur.is_thai {
            let mut token = String::new();
            while idx < clusters.len()
                && !clusters[idx].is_thai
                && !clusters[idx].text.chars().all(|c| c.is_whitespace())
                && clusters[idx].text != "\u{200B}"
            {
                token.push_str(&clusters[idx].text);
                let ends_break = token.ends_with('/') || token.ends_with('·') || token.ends_with('-');
                idx += 1;
                if ends_break {
                    break;
                }
            }
            if !token.is_empty() {
                out.push(token);
            }
            continue;
        }

        // Contiguous Thai cluster slice: collect Thai run first, then segment safely at cluster indices.
        let run_start = idx;
        while idx < clusters.len() && clusters[idx].is_thai {
            idx += 1;
        }
        segment_thai_cluster_run(&clusters[run_start..idx], &mut out);
    }

    out
}

fn segment_thai_cluster_run(run: &[ThaiCluster], out: &mut Vec<String>) {
    let mut pos = 0usize;
    while pos < run.len() {
        // Build remaining slice from `pos` for longest dictionary match on cluster boundaries.
        let remaining: String = run[pos..].iter().map(|c| c.text.as_str()).collect();
        let mut best_cluster_len = 0usize;
        let mut best_byte_len = 0usize;

        for word in THAI_WRAP_LEXICON {
            if remaining.starts_with(word) && word.len() > best_byte_len {
                // Verify `word.len()` lands cleanly on a cluster boundary!
                let mut acc_bytes = 0usize;
                let mut matched_clusters = 0usize;
                for c in &run[pos..] {
                    acc_bytes += c.text.len();
                    matched_clusters += 1;
                    if acc_bytes == word.len() {
                        best_cluster_len = matched_clusters;
                        best_byte_len = word.len();
                        break;
                    }
                    if acc_bytes > word.len() {
                        break;
                    }
                }
            }
        }

        if best_cluster_len > 0 {
            let token: String = run[pos..pos + best_cluster_len]
                .iter()
                .map(|c| c.text.as_str())
                .collect();
            out.push(token);
            pos += best_cluster_len;
            continue;
        }

        // Fallback orthographic syllable-safe grouping: group up to next leading vowel or 4 clusters,
        // never ending before a trailing non-starter (`ะ`, `า`, `ำ`, `ๆ`, `ฯ`, combining mark, `์`).
        let mut end = (pos + 1).min(run.len());
        while end < run.len() {
            let next_first = run[end].text.chars().next();
            let prev_has_thanthakhat = run[end - 1].text.contains('\u{0E4C}');
            if prev_has_thanthakhat {
                // Thanthakhat ends a syllable cleanly.
                break;
            }
            if let Some(ch) = next_first {
                if is_thai_trailing_non_starter(ch) || ch == 'ย' && run[end].text == "ย" && end == pos + 1 {
                    end += 1;
                    continue;
                }
                if is_thai_leading_vowel(ch) {
                    break;
                }
                if end - pos >= 3 && is_thai_consonant(ch) {
                    break;
                }
                // Keep short coda consonant attached when next token doesn't start a new vowel mark
                if end - pos < 2 && is_thai_consonant(ch) {
                    end += 1;
                    continue;
                }
            }
            break;
        }

        let token: String = run[pos..end].iter().map(|c| c.text.as_str()).collect();
        out.push(token);
        pos = end;
    }
}

fn measure_text_px(text: &str, font_px: f32) -> f32 {
    analyze_clusters(text)
        .iter()
        .map(|c| c.estimated_em_advance * font_px)
        .sum()
}

/// Wrap normalized Thai/mixed text cleanly for the target Rokid optical profile without
/// ever breaking inside a Thai grapheme cluster.
pub fn wrap_thai_safe(
    text: &str,
    profile: RokidDeviceProfile,
    policy: TypographyPolicy,
) -> WrapResult {
    let spec = profile.spec();
    let norm = normalize_thai_nfc(text);
    let trimmed = norm.normalized.trim();
    let clusters = analyze_clusters(trimmed);
    let max_tiers = max_vertical_tiers(&clusters);
    let mut issues = Vec::new();

    if norm.orphaned_marks > 0 {
        issues.push(WrapIssue {
            code: "THAI_ORPHANED_MARK".to_string(),
            message: format!(
                "Found {} orphaned Thai combining mark(s) lacking a host base consonant.",
                norm.orphaned_marks
            ),
        });
    }

    let bloom_legibility_risk = policy.font_px < spec.min_thai_font_px;
    if bloom_legibility_risk {
        issues.push(WrapIssue {
            code: "THAI_BLOOM_SIZE_RISK".to_string(),
            message: format!(
                "Font size {:.1}px is below {:.1}px optical minimum for {} (risk of waveguide halation).",
                policy.font_px, spec.min_thai_font_px, spec.id
            ),
        });
    }

    let tone_clipping_risk = max_tiers >= 3
        && (policy.line_height_ratio < spec.min_line_height_ratio || policy.top_clearance_px < 4.0)
        || (max_tiers >= 2 && policy.line_height_ratio < 1.30);
    if tone_clipping_risk {
        issues.push(WrapIssue {
            code: "THAI_TONE_CLIPPING_RISK".to_string(),
            message: format!(
                "Stacked Thai tiers ({}) with line-height {:.2} and top clearance {:.1}px risk Level +2 tone clipping (require >= {:.2} and >= 4px).",
                max_tiers, policy.line_height_ratio, policy.top_clearance_px, spec.min_line_height_ratio
            ),
        });
    }

    if trimmed.is_empty() {
        return WrapResult {
            normalized_text: norm.normalized,
            lines: Vec::new(),
            max_line_width_px: 0.0,
            total_height_px: 0.0,
            max_vertical_tiers: 0,
            mid_cluster_split_count: 0,
            tone_clipping_risk,
            bloom_legibility_risk,
            horizontal_overflow: false,
            vertical_overflow: false,
            issues,
        };
    }

    let max_width = spec.safe_width_px as f32;
    let tokens = segment_thai_breakable_tokens(trimmed);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for token in tokens {
        let is_ws = token.chars().all(|c| c.is_whitespace());
        if is_ws {
            if !current.is_empty() && !current.ends_with(' ') {
                let candidate = format!("{current} ");
                if measure_text_px(&candidate, policy.font_px) <= max_width {
                    current = candidate;
                } else {
                    lines.push(current.trim_end().to_string());
                    current.clear();
                }
            }
            continue;
        }

        let candidate = format!("{current}{token}");
        if measure_text_px(&candidate, policy.font_px) <= max_width {
            current = candidate;
            continue;
        }

        if !current.trim().is_empty() {
            lines.push(current.trim_end().to_string());
            current.clear();
        }

        if measure_text_px(&token, policy.font_px) <= max_width {
            current = token;
        } else {
            // Single unspaced token wider than viewport: split strictly along ThaiCluster boundaries.
            let token_clusters = analyze_clusters(&token);
            for cluster in token_clusters {
                let next = format!("{current}{}", cluster.text);
                if !current.is_empty() && measure_text_px(&next, policy.font_px) > max_width {
                    lines.push(current);
                    current = cluster.text;
                } else {
                    current = next;
                }
            }
        }
    }

    if !current.trim().is_empty() {
        lines.push(current.trim_end().to_string());
    }

    let mut max_line_width_px = 0.0f32;
    let mut mid_cluster_split_count = 0usize;
    for line in &lines {
        let w = measure_text_px(line, policy.font_px);
        if w > max_line_width_px {
            max_line_width_px = w;
        }
        let line_clusters = analyze_clusters(line);
        mid_cluster_split_count += line_clusters
            .iter()
            .filter(|c| c.has_orphaned_mark)
            .count()
            .saturating_sub(norm.orphaned_marks);
    }

    let line_step_px = policy.font_px * policy.line_height_ratio;
    let total_height_px = (lines.len() as f32) * line_step_px + policy.top_clearance_px;
    let horizontal_overflow = max_line_width_px > max_width + 0.5;
    let vertical_overflow = total_height_px > (spec.safe_height_px as f32) + 0.5;

    if horizontal_overflow {
        issues.push(WrapIssue {
            code: "HORIZONTAL_OVERFLOW".to_string(),
            message: format!(
                "Line width {:.1}px exceeds safe width {}px.",
                max_line_width_px, spec.safe_width_px
            ),
        });
    }
    if vertical_overflow {
        issues.push(WrapIssue {
            code: "VERTICAL_OVERFLOW".to_string(),
            message: format!(
                "Wrapped height {:.1}px ({} lines) exceeds safe height {}px.",
                total_height_px,
                lines.len(),
                spec.safe_height_px
            ),
        });
    }

    WrapResult {
        normalized_text: norm.normalized,
        lines,
        max_line_width_px,
        total_height_px,
        max_vertical_tiers: max_tiers,
        mid_cluster_split_count,
        tone_clipping_risk,
        bloom_legibility_risk,
        horizontal_overflow,
        vertical_overflow,
        issues,
    }
}

/// Truncate text strictly on a Thai grapheme cluster boundary, appending `…` cleanly.
pub fn truncate_thai_safe(text: &str, max_width_px: f32, font_px: f32) -> String {
    let norm = normalize_thai_nfc(text);
    let clusters = analyze_clusters(&norm.normalized);
    if measure_text_px(&norm.normalized, font_px) <= max_width_px {
        return norm.normalized;
    }
    let ellipsis_px = 0.85 * font_px;
    let budget = (max_width_px - ellipsis_px).max(0.0);
    let mut out = String::new();
    let mut used = 0.0f32;
    for cluster in clusters {
        let adv = cluster.estimated_em_advance * font_px;
        if !out.is_empty() && used + adv > budget {
            break;
        }
        if used + adv > budget {
            break;
        }
        out.push_str(&cluster.text);
        used += adv;
    }
    out.push('…');
    out
}
