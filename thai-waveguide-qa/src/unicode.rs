use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThaiTier {
    Lower,
    Baseline,
    Upper,
    Top,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThaiCluster {
    pub text: String,
    pub has_base: bool,
    pub has_lower_vowel: bool,
    pub has_upper_vowel: bool,
    pub has_tone_or_top: bool,
    pub has_sara_am: bool,
    pub has_orphaned_mark: bool,
    pub vertical_tiers: u8,
    pub is_thai: bool,
    pub estimated_em_advance: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizationReport {
    pub raw: String,
    pub normalized: String,
    pub changed: bool,
    pub repaired_sara_am: usize,
    pub orphaned_marks: usize,
}

#[inline]
pub fn is_thai_char(ch: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&ch)
}

#[inline]
pub fn is_thai_consonant(ch: char) -> bool {
    ('\u{0E01}'..='\u{0E2E}').contains(&ch)
}

#[inline]
pub fn is_thai_lower_vowel(ch: char) -> bool {
    matches!(ch, '\u{0E38}'..='\u{0E3A}')
}

#[inline]
pub fn is_thai_upper_vowel(ch: char) -> bool {
    matches!(
        ch,
        '\u{0E31}' | '\u{0E34}'..='\u{0E37}' | '\u{0E47}' | '\u{0E4D}'
    )
}

#[inline]
pub fn is_thai_top_mark(ch: char) -> bool {
    matches!(ch, '\u{0E48}'..='\u{0E4C}' | '\u{0E4E}')
}

#[inline]
pub fn is_thai_tone_mark(ch: char) -> bool {
    matches!(ch, '\u{0E48}'..='\u{0E4B}')
}

#[inline]
pub fn is_thai_combining_mark(ch: char) -> bool {
    is_thai_lower_vowel(ch) || is_thai_upper_vowel(ch) || is_thai_top_mark(ch)
}

/// Normalize text to Unicode NFC and repair decomposed Thai Sara Am sequences:
/// `Nikhahit (U+0E4D) + [optional tone mark U+0E48..=U+0E4B] + Sara Aa (U+0E32)`
/// -> `[optional tone mark] + Sara Am (U+0E33)`.
pub fn normalize_thai_nfc(input: &str) -> NormalizationReport {
    let nfc: String = input.nfc().collect();
    let chars: Vec<char> = nfc.chars().collect();
    let mut repaired = String::with_capacity(nfc.len());
    let mut repaired_sara_am = 0usize;
    let mut idx = 0usize;

    while idx < chars.len() {
        if chars[idx] == '\u{0E4D}' {
            if idx + 1 < chars.len() && chars[idx + 1] == '\u{0E32}' {
                repaired.push('\u{0E33}');
                repaired_sara_am += 1;
                idx += 2;
                continue;
            }
            if idx + 2 < chars.len() && is_thai_tone_mark(chars[idx + 1]) && chars[idx + 2] == '\u{0E32}'
            {
                repaired.push(chars[idx + 1]);
                repaired.push('\u{0E33}');
                repaired_sara_am += 1;
                idx += 3;
                continue;
            }
        }
        repaired.push(chars[idx]);
        idx += 1;
    }

    let final_norm: String = repaired.nfc().collect();
    let clusters = analyze_clusters(&final_norm);
    let orphaned_marks = clusters.iter().filter(|c| c.has_orphaned_mark).count();

    NormalizationReport {
        raw: input.to_string(),
        changed: final_norm != input,
        normalized: final_norm,
        repaired_sara_am,
        orphaned_marks,
    }
}

fn classify_cluster(raw: &str) -> ThaiCluster {
    let mut has_base = false;
    let mut has_lower_vowel = false;
    let mut has_upper_vowel = false;
    let mut has_tone_or_top = false;
    let mut has_sara_am = false;
    let mut is_thai = false;
    let mut first_char: Option<char> = None;

    for ch in raw.chars() {
        if first_char.is_none() {
            first_char = Some(ch);
        }
        if is_thai_char(ch) {
            is_thai = true;
        }
        if ch == '\u{0E33}' {
            has_sara_am = true;
            has_upper_vowel = true;
            if !has_base {
                // Sara Am carries its own trailing glyph component when attached or standalone.
                has_base = true;
            }
        } else if is_thai_lower_vowel(ch) {
            has_lower_vowel = true;
        } else if is_thai_upper_vowel(ch) {
            has_upper_vowel = true;
        } else if is_thai_top_mark(ch) {
            has_tone_or_top = true;
        } else {
            has_base = true;
        }
    }

    let has_orphaned_mark = first_char.is_some_and(is_thai_combining_mark);
    let vertical_tiers = if is_thai {
        u8::from(has_base || has_orphaned_mark)
            + u8::from(has_lower_vowel)
            + u8::from(has_upper_vowel)
            + u8::from(has_tone_or_top)
    } else {
        1
    };

    let estimated_em_advance = estimate_cluster_em_advance(raw, has_sara_am, is_thai);

    ThaiCluster {
        text: raw.to_string(),
        has_base,
        has_lower_vowel,
        has_upper_vowel,
        has_tone_or_top,
        has_sara_am,
        has_orphaned_mark,
        vertical_tiers,
        is_thai,
        estimated_em_advance,
    }
}

fn estimate_cluster_em_advance(cluster: &str, has_sara_am: bool, is_thai: bool) -> f32 {
    let mut base_char = None;
    for ch in cluster.chars() {
        if !is_thai_combining_mark(ch) && ch != '\u{0E33}' {
            base_char = Some(ch);
            break;
        }
    }
    let ch = match base_char {
        Some(c) => c,
        None => return if has_sara_am { 0.65 } else { 0.40 },
    };

    if ch.is_whitespace() {
        return 0.30;
    }
    if is_cjk(ch) {
        return 1.02;
    }
    if is_thai {
        let base_adv = match ch {
            'ญ' | 'ฐ' | 'ฒ' | 'ณ' | 'ม' | 'ฬ' => 0.66,
            'เ' | 'โ' | 'ใ' | 'ไ' | 'า' | 'ะ' => 0.45,
            'แ' => 0.72,
            _ => 0.56,
        };
        return if has_sara_am { base_adv + 0.38 } else { base_adv };
    }
    match ch {
        'i' | 'l' | 'I' | '|' | '.' | ',' | ':' | ';' | '!' => 0.32,
        'W' | 'M' | '—' | '…' => 0.85,
        c if c.is_ascii_uppercase() => 0.68,
        _ => 0.56,
    }
}

#[inline]
fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3000..=0x303F | 0x4E00..=0x9FFF | 0xFF00..=0xFFEF
    )
}

/// Segment text into orthographic Thai/Unicode clusters, ensuring combining marks and
/// Thai Sara Am (`ำ` U+0E33) never detach from their host base consonant.
pub fn analyze_clusters(input: &str) -> Vec<ThaiCluster> {
    if input.is_empty() {
        return Vec::new();
    }

    let mut raw_clusters: Vec<String> = Vec::new();
    for grapheme in input.graphemes(true) {
        let first = grapheme.chars().next();
        let should_attach_prev = match first {
            Some('\u{0E33}') => raw_clusters.last().is_some_and(|prev| {
                prev.chars()
                    .next()
                    .is_some_and(is_thai_consonant)
            }),
            Some(c) if is_thai_combining_mark(c) => raw_clusters.last().is_some_and(|prev| {
                prev.chars().next().is_some_and(|p| is_thai_char(p) && !p.is_whitespace())
            }),
            _ => false,
        };

        if should_attach_prev {
            if let Some(prev) = raw_clusters.last_mut() {
                prev.push_str(grapheme);
            }
        } else {
            raw_clusters.push(grapheme.to_string());
        }
    }

    raw_clusters.into_iter().map(|s| classify_cluster(&s)).collect()
}

pub fn max_vertical_tiers(clusters: &[ThaiCluster]) -> u8 {
    clusters.iter().map(|c| c.vertical_tiers).max().unwrap_or(0)
}
