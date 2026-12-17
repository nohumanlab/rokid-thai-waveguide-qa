use crate::unicode::normalize_thai_nfc;
use crate::viewport::{wrap_thai_safe, RokidDeviceProfile, TypographyPolicy, WrapResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum QaStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaCaseInput {
    pub id: String,
    pub category: String,
    pub label: String,
    pub text: String,
    pub profile: RokidDeviceProfile,
    pub policy: TypographyPolicy,
    pub expect_pass: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaCaseResult {
    pub id: String,
    pub category: String,
    pub label: String,
    pub profile_id: String,
    pub status: QaStatus,
    pub expect_pass: bool,
    pub expectation_matched: bool,
    pub repaired_sara_am: usize,
    pub orphaned_marks: usize,
    pub wrap: WrapResult,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaMatrixReport {
    pub project: String,
    pub organization: String,
    pub website: String,
    pub total_cases: usize,
    pub expectation_matched_count: usize,
    pub pass_count: usize,
    pub warn_count: usize,
    pub fail_count: usize,
    pub cases: Vec<QaCaseResult>,
}

pub fn default_qa_suite() -> Vec<QaCaseInput> {
    let safe_18 = TypographyPolicy::safe_hud();
    let safe_20 = TypographyPolicy {
        font_px: 20.0,
        line_height_ratio: 1.55,
        top_clearance_px: 8.0,
    };

    vec![
        QaCaseInput {
            id: "word-japan".into(),
            category: "4-level-lexicon".into(),
            label: "ญี่ปุ่น (ญ+ี+่ & ป+ุ+่)".into(),
            text: "ญี่ปุ่น".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "word-adult".into(),
            category: "4-level-lexicon".into(),
            label: "ผู้ใหญ่ (ผ+ู+้ Level -1/+2)".into(),
            text: "ผู้ใหญ่".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "word-gratitude".into(),
            category: "4-level-lexicon".into(),
            label: "กตัญญู (ต+ั & contextual tail-less ญ+ู)".into(),
            text: "กตัญญู".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "word-rights".into(),
            category: "4-level-lexicon".into(),
            label: "สิทธิ์ (ท+ิ+์ upper vowel + thanthakhat)".into(),
            text: "สิทธิ์".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "word-strong".into(),
            category: "4-level-lexicon".into(),
            label: "แข็งแกร่ง (ข+็ & ร+่)".into(),
            text: "แข็งแกร่ง".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "word-honey".into(),
            category: "4-level-lexicon".into(),
            label: "น้ำผึ้ง (น+้+ำ Sara Am + tone)".into(),
            text: "น้ำผึ้ง".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "word-greeting".into(),
            category: "4-level-lexicon".into(),
            label: "สวัสดีครับ (greeting multi-tier)".into(),
            text: "สวัสดีครับ".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_20,
            expect_pass: true,
        },
        QaCaseInput {
            id: "gen1-all-seven".into(),
            category: "gen1-viewport".into(),
            label: "Gen 1 (640×480) 7-word matrix".into(),
            text: "ญี่ปุ่น ผู้ใหญ่ กตัญญู สิทธิ์ แข็งแกร่ง น้ำผึ้ง สวัสดีครับ".into(),
            profile: RokidDeviceProfile::Gen1_640x480,
            policy: safe_18,
            expect_pass: true,
        },
        QaCaseInput {
            id: "synthetic-4-tier-stress".into(),
            category: "4-level-stress".into(),
            label: "Simultaneous 4-tier cluster stress (ปุิ๋ กุึ๋ ตุิ๊)".into(),
            text: "ป\u{0E38}\u{0E34}\u{0E4B} ก\u{0E38}\u{0E36}\u{0E4B} ต\u{0E38}\u{0E34}\u{0E4A}".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: TypographyPolicy {
                font_px: 20.0,
                line_height_ratio: 1.65,
                top_clearance_px: 10.0,
            },
            expect_pass: true,
        },
        QaCaseInput {
            id: "gen2-transit-wrap".into(),
            category: "gen2-viewport".into(),
            label: "Gen 2 (480×380) unspaced Thai transit wrap".into(),
            text: "สวัสดีครับเดินตรงไปยังสถานีรถไฟฟ้าสยามทางออก2ใช้เวลาประมาณสองนาที".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_18,
            expect_pass: true,
        },
        QaCaseInput {
            id: "mixed-th-en-zh".into(),
            category: "multilingual-hud".into(),
            label: "Mixed TH/EN/ZH translation line".into(),
            text: "สวัสดีครับ / Hello / 你好 · BTS สยาม 180 ม.".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_18,
            expect_pass: true,
        },
        QaCaseInput {
            id: "sara-am-decomposed-repair".into(),
            category: "unicode-nfc".into(),
            label: "Decomposed Nikhahit+Tone+SaraAa repair".into(),
            text: "\u{0E19}\u{0E4D}\u{0E49}\u{0E32}\u{0E1C}\u{0E36}\u{0E49}\u{0E07}".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_18,
            expect_pass: true,
        },
        QaCaseInput {
            id: "rokid-color-safe".into(),
            category: "color-viewport".into(),
            label: "Rokid Color (480×352) safe Thai body".into(),
            text: "เอากาแฟดำเย็นไม่ใส่น้ำตาลหนึ่งแก้วครับ".into(),
            profile: RokidDeviceProfile::RokidColor480x352,
            policy: safe_18,
            expect_pass: true,
        },
        QaCaseInput {
            id: "edge-empty-string".into(),
            category: "edge-case".into(),
            label: "Empty string graceful handling".into(),
            text: "".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_18,
            expect_pass: true,
        },
        QaCaseInput {
            id: "probe-tight-lh-clip".into(),
            category: "negative-probe".into(),
            label: "Negative Probe: Starter 24px/24px line-height clips Level +2 tones".into(),
            text: "ญี่ปุ่น น้ำผึ้ง สิทธิ์".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: TypographyPolicy {
                font_px: 24.0,
                line_height_ratio: 1.0,
                top_clearance_px: 0.0,
            },
            expect_pass: false,
        },
        QaCaseInput {
            id: "probe-bloom-11px".into(),
            category: "negative-probe".into(),
            label: "Negative Probe: 11px monochrome caption risks waveguide bloom".into(),
            text: "ญี่ปุ่น ผู้ใหญ่ น้ำผึ้ง".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: TypographyPolicy {
                font_px: 11.0,
                line_height_ratio: 1.55,
                top_clearance_px: 6.0,
            },
            expect_pass: false,
        },
        QaCaseInput {
            id: "probe-orphaned-mark".into(),
            category: "negative-probe".into(),
            label: "Negative Probe: Orphaned leading tone mark".into(),
            text: "\u{0E48}สวัสดี".into(),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: safe_18,
            expect_pass: false,
        },
        QaCaseInput {
            id: "probe-vertical-overflow".into(),
            category: "negative-probe".into(),
            label: "Negative Probe: Multi-paragraph overflow beyond 328px safe height".into(),
            text: "สวัสดีครับ เดินตรงไปยังสถานีรถไฟฟ้าสยาม แล้วต่อสายสุขุมวิทไปสถานีอโศก เปลี่ยนไปรถไฟฟ้าใต้ดินสายสีน้ำเงินมุ่งหน้าพระรามเก้า จากนั้นใช้ทางออกสองเดินต่ออีกประมาณสี่ร้อยเมตรถึงหน้าอาคารสำนักงานใหญ่ฝั่งขวา กรุณาระวังทางต่างระดับบริเวณทางเชื่อมสกายวอล์กด้วยครับ และหากฝนตกกรุณาใช้ทางเดินมีหลังคาด้านข้างอาคาร เพื่อความปลอดภัยระหว่างเดินทางในชั่วโมงเร่งด่วน ขอบคุณมากครับ".repeat(2),
            profile: RokidDeviceProfile::Gen2_480x380,
            policy: TypographyPolicy {
                font_px: 22.0,
                line_height_ratio: 1.60,
                top_clearance_px: 10.0,
            },
            expect_pass: false,
        },
    ]
}

pub fn run_qa_matrix(cases: &[QaCaseInput]) -> QaMatrixReport {
    let mut results = Vec::with_capacity(cases.len());
    let mut pass_count = 0usize;
    let mut warn_count = 0usize;
    let mut fail_count = 0usize;
    let mut expectation_matched_count = 0usize;

    for case in cases {
        let norm = normalize_thai_nfc(&case.text);
        let wrap = wrap_thai_safe(&case.text, case.profile, case.policy);
        let has_blocking = wrap.tone_clipping_risk
            || wrap.bloom_legibility_risk
            || wrap.horizontal_overflow
            || wrap.vertical_overflow
            || wrap.mid_cluster_split_count > 0
            || norm.orphaned_marks > 0;

        let status = if has_blocking {
            fail_count += 1;
            QaStatus::Fail
        } else if !wrap.issues.is_empty() {
            warn_count += 1;
            QaStatus::Warn
        } else {
            pass_count += 1;
            QaStatus::Pass
        };

        let passed = status == QaStatus::Pass;
        let expectation_matched = passed == case.expect_pass;
        if expectation_matched {
            expectation_matched_count += 1;
        }

        results.push(QaCaseResult {
            id: case.id.clone(),
            category: case.category.clone(),
            label: case.label.clone(),
            profile_id: case.profile.spec().id.to_string(),
            status,
            expect_pass: case.expect_pass,
            expectation_matched,
            repaired_sara_am: norm.repaired_sara_am,
            orphaned_marks: norm.orphaned_marks,
            wrap,
        });
    }

    QaMatrixReport {
        project: "Rokid Thai AR Companion".to_string(),
        organization: "NoHuman Lab".to_string(),
        website: "https://nohumanlab.com".to_string(),
        total_cases: results.len(),
        expectation_matched_count,
        pass_count,
        warn_count,
        fail_count,
        cases: results,
    }
}
