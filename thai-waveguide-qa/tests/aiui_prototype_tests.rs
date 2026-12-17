use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn companion_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .join("aiui-thai-companion")
}

fn extract_tag_block<'a>(source: &'a str, open_tag: &str, close_tag: &str) -> &'a str {
    let start = source.find(open_tag).expect(open_tag) + open_tag.len();
    let end = source[start..].find(close_tag).expect(close_tag) + start;
    source[start..end].trim()
}

fn run_node_with_timeout(script_path: &std::path::Path, timeout: Duration) {
    let mut child = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(script_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| {
            panic!("fail-closed: Node.js 20+ runtime required for AIUI script verification: {e}")
        });

    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("poll node child") {
            let out = child.wait_with_output().expect("collect node output");
            assert!(
                status.success(),
                "node runtime verification failed: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            return;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            panic!("node runtime verification timed out after {:?}", timeout);
        }
        thread::sleep(Duration::from_millis(15));
    }
}

#[test]
fn aiui_manifest_fonts_and_page_contract_are_valid() {
    let root = companion_dir();
    let app_json_raw = fs::read_to_string(root.join("app.json")).expect("read app.json");
    let app_json: Value = serde_json::from_str(&app_json_raw).expect("parse app.json");

    let pages = app_json["pages"].as_array().expect("pages array");
    assert_eq!(pages.len(), 1);
    for page in pages {
        let rel = page.as_str().expect("page path str");
        assert!(root.join(format!("{rel}.ink")).exists(), "missing {rel}.ink");
    }

    let fonts = app_json["fonts"].as_array().expect("fonts array");
    assert_eq!(fonts.len(), 2);
    for font in fonts {
        let src = font["src"].as_str().expect("font src");
        let fp = root.join(src);
        assert!(fp.exists(), "missing bundled font {}", fp.display());
        assert!(fs::metadata(&fp).unwrap().len() > 50_000);
    }

    let perms = app_json["permissions"].as_array().expect("permissions");
    let perm_strs: Vec<&str> = perms.iter().filter_map(Value::as_str).collect();
    assert!(!perm_strs.is_empty(), "declared permissions must not be empty");
    let allowed_aiui_perms = ["RECORD_AUDIO", "GEOLOCATION"];
    for perm in &perm_strs {
        assert!(
            allowed_aiui_perms.contains(perm),
            "unexpected permission {perm} outside prototype allowlist"
        );
    }
}

#[test]
fn ink_runtime_script_executes_scenes_error_gates_and_cleanup_with_timeout() {
    let root = companion_dir();
    let ink = fs::read_to_string(root.join("pages/index/index.ink")).expect("read index.ink");

    let def_json: Value = serde_json::from_str(extract_tag_block(&ink, "<script def>", "</script>"))
        .expect("valid <script def> JSON");
    assert_eq!(def_json["schema"]["data"]["additionalProperties"], false);
    let props = def_json["schema"]["data"]["properties"]
        .as_object()
        .expect("schema properties object");
    assert_eq!(props["scene"]["default"], "translate");
    let schema_keys: Vec<String> = props.keys().cloned().collect();
    let schema_scenes: Vec<String> = props["scene"]["enum"]
        .as_array()
        .expect("scene enum")
        .iter()
        .filter_map(|v| v.as_str().map(ToString::to_string))
        .collect();
    assert_eq!(schema_scenes.len(), 3);
    assert_eq!(schema_keys.len(), 3);
    assert_eq!(ink.matches("function normalizeThaiNfc").count(), 1);
    assert!(!ink.contains(" --- "));
    // Verify @media (target: _current) does not hide .error-box
    let compact_block = extract_tag_block(&ink, "@media (target: _current) {", "}");
    assert!(!compact_block.contains("error-box"));

    let setup_js = extract_tag_block(&ink, "<script setup lang=\"ts\">", "</script>");
    let rewritten = setup_js.replace(
        "import { LanguageModel } from 'language-model';",
        "let __lmMode = 'unavailable';\n\
         const LanguageModel = {\n\
           availability: async () => __lmMode === 'unavailable' ? 'unavailable' : 'available',\n\
           create: async () => ({\n\
             prompt: async () => __lmMode === 'hang' ? new Promise(() => {}) : (__lmMode === 'bad_json' ? '{broken' : JSON.stringify({ th: 'น้ำผึ้ง', en: 'Honey', zh: '蜂蜜' })),\n\
             destroy() {}\n\
           })\n\
         };",
    );

    let harness = format!(
        "{rewritten}\n\n\
        const assert = (cond: boolean, msg: string) => {{ if (!cond) throw new Error(msg); }};\n\
        assert(Object.is(JSON.stringify(Object.values(SCHEMA_KEYS).sort()), JSON.stringify({schema_keys:?}.sort())), 'SCHEMA_KEYS must match <script def>');\n\
        assert(Object.is(JSON.stringify(Object.values(SCENE_IDS).sort()), JSON.stringify({schema_scenes:?}.sort())), 'SCENE_IDS must match <script def>');\n\
        const makePage = () => {{ const p: any = Object.assign({{}}, __exported); p.data = JSON.parse(JSON.stringify(__exported.data)); p.setData = function(patch: Record<string, unknown>) {{ Object.assign(this.data, patch); }}; return p; }};\n\
        // 1. Unknown scene fallback + empty/whitespace + oversize truncation + Sara Am repair + invalid switchScene blocked\n\
        const p1 = makePage();\n\
        await p1.onLoad({{ [SCHEMA_KEYS.SCENE]: 'nonexistent', [SCHEMA_KEYS.PHRASE]: '', [SCHEMA_KEYS.SAMPLE_TEXT]: '\\u0E04\\u0E4D\\u0E32' }});\n\
        assert(Object.is(p1.data.activeScene, SCENE_IDS.TRANSLATE) && p1.data.statusError.includes('UNKNOWN SCENE'), 'invalid scene must fail closed with notice');\n\
        assert(Object.is(p1.data.qaWord, 'คำ'), 'decomposed Sara Am sampleText must repair to คำ');\n\
        await p1.switchScene('bogus-scene');\n\
        assert(Object.is(p1.data.activeScene, SCENE_IDS.TRANSLATE) && p1.data.statusError.includes('INVALID SCENE STATE BLOCKED'), 'direct switchScene with invalid state must fail closed');\n\
        p1.handleTabTap({{ currentTarget: {{ dataset: {{ scene: 'bogus-tab' }} }} }});\n\
        assert(Object.is(p1.data.activeScene, SCENE_IDS.TRANSLATE) && p1.data.statusError.includes('INVALID TAB TARGET BLOCKED'), 'tap on invalid tab must fail closed');\n\
        const huge = 'น้ำ'.repeat(200);\n\
        await p1.onLoad({{ [SCHEMA_KEYS.PHRASE]: huge }});\n\
        assert(p1.data.thLine.endsWith('\\u2026'), 'oversize phrase must truncate at cluster boundary');\n\
        // 2. Offline unavailable, hanging timeout, malformed JSON, and live LLM paths\n\
        __lmMode = 'unavailable';\n\
        await p1.tryLiveTranslation('test');\n\
        assert(Object.is(p1.data.translateMode, 'SIMULATOR OFFLINE FALLBACK'), 'unavailable LLM fallback failed');\n\
        __lmMode = 'hang';\n\
        await p1.tryLiveTranslation('test', 30);\n\
        assert(Object.is(p1.data.translateMode, 'OFFLINE VERIFIED FALLBACK'), 'LLM timeout must fail closed');\n\
        __lmMode = 'bad_json';\n\
        await p1.tryLiveTranslation('test');\n\
        assert(Object.is(p1.data.translateMode, 'OFFLINE VERIFIED FALLBACK'), 'bad JSON must fail closed');\n\
        __lmMode = 'ok';\n\
        await p1.tryLiveTranslation('test');\n\
        assert(Object.is(p1.data.translateMode, 'HOST LLM LIVE') && Object.is(p1.data.thLine, 'น้ำผึ้ง'), 'live LLM update failed');",
        schema_keys = schema_keys,
        schema_scenes = schema_scenes,
    );
    let harness = format!(
        "{harness}\n\
        // 3. Transit offline (no geolocation) + permission denied pre-check -> never calls watchPosition\n\
        Object.defineProperty(globalThis, 'navigator', {{ configurable: true, value: {{}} }});\n\
        await p1.switchScene(SCENE_IDS.TRANSIT);\n\
        assert(Object.is(p1.data.gpsStatus, 'GPS N/A · DEMO WAYPOINTS') && p1.data.statusError.includes('DEMO BTS/MRT WAYPOINTS'), 'missing GPS must fail closed with banner');\n\
        let watchCalls = 0, clearedId: number | null = null;\n\
        Object.defineProperty(globalThis, 'navigator', {{ configurable: true, value: {{ permissions: {{ query: async () => ({{ state: 'denied' }}) }}, geolocation: {{ watchPosition: () => {{ watchCalls += 1; return 99; }}, clearWatch: (id: number) => {{ clearedId = id; }} }} }} }});\n\
        await p1.switchScene(SCENE_IDS.TRANSIT);\n\
        assert(Object.is(watchCalls, 0) && p1.data.gpsStatus.includes('DENIED') && p1.data.statusError.includes('LOCATION DENIED'), 'permission denial must fail closed');\n\
        // 4. Geolocation watch error callback + lock + clearWatch cleanup\n\
        Object.defineProperty(globalThis, 'navigator', {{ configurable: true, value: {{ permissions: {{ query: async () => ({{ state: 'granted' }}) }}, geolocation: {{ watchPosition: (ok: any, err: any) => {{ watchCalls += 1; err({{ code: 1 }}); ok({{ coords: {{ accuracy: 4.6 }} }}); return 77; }}, clearWatch: (id: number) => {{ clearedId = id; }} }} }} }});\n\
        await p1.ensureLocationWatch();\n\
        assert(Object.is(watchCalls, 1) && Object.is(p1.data.gpsStatus, 'GPS LOCK ±5M') && Object.is(p1.data.statusError, ''), 'watchPosition lock failed');\n\
        p1.onHide();\n\
        assert(Object.is(clearedId, 77), 'onHide must clearWatch');\n\
        // 5. Thai-QA offline ASR + SpeechRecognition error + abort cleanup + no-echo check\n\
        await p1.switchScene(SCENE_IDS.THAI_QA);\n\
        p1.toggleVoice();\n\
        assert(p1.data.statusError.includes('ASR UNAVAILABLE IN PREVIEW'), 'missing ASR notice missing');\n\
        let aborted = false;\n\
        (globalThis as any).SpeechRecognition = class {{ start() {{}} abort() {{ aborted = true; }} }};\n\
        p1.toggleVoice();\n\
        p1.recognition.onerror({{ error: 'not-allowed', message: 'secret_token_should_not_echo' }});\n\
        assert(p1.data.statusError.includes('MIC PERMISSION DENIED'), 'ASR denial error missing');\n\
        assert(!p1.data.statusError.includes('secret_token'), 'error banner must not echo raw upstream error details');\n\
        p1.onUnload();\n\
        assert(Object.is(aborted, true), 'onUnload must abort ASR');\n",
    )
    .replace("export default {", "const __exported = {");

    let tmp = tempfile::TempDir::new().expect("temp dir");
    let script_path = tmp.path().join("ink_smoke.mts");
    fs::write(&script_path, harness).expect("write harness");
    run_node_with_timeout(&script_path, Duration::from_secs(5));
}
