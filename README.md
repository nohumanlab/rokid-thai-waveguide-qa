# Rokid Thai AR Companion & 4-Level Waveguide QA Suite

**NoHuman Lab** (Bangkok) · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab](https://github.com/nohumanlab) · `hello@nohumanlab.com`

Open-source **Thai-native AIUI AR Companion** (`@yodaos-pkg/aix-cli@0.14.0`, `@yodaos-pkg/ink@0.21.1`) and **Pure-Rust Thai 4-Level Waveguide QA Suite** for Rokid Glasses (`Gen 1 640×480`, `Gen 2 480×380`, `Rokid Color 480×352`).

---

## Side-by-Side Optical Proof (`#40FF5E` · HarfBuzz OpenType Shaped)

![Before vs After Thai Waveguide Optical Proof](assets/hud_before_after_thai_clipping.png)

> *Note: The HUD PNGs below are deterministic HarfBuzz (`rustybuzz`) + `NotoSansThai` monochrome-green (`#40FF5E` on `#000000`) optical renders generated offline by `thai-waveguide-qa`, separate from physical device camera captures.*

| Scene 1 — TH/EN/ZH Translate | Scene 2 — Bangkok BTS/MRT Transit | Scene 3 — Thai 4-Level QA (`18/18`) |
| :---: | :---: | :---: |
| ![Scene 1 Translate](assets/hud_gen2_480x380_scene1_translate.png) | ![Scene 2 Transit](assets/hud_gen2_480x380_scene2_transit.png) | ![Scene 3 Thai QA](assets/hud_gen2_480x380_scene3_thai_4level_qa.png) |

---

## Three Verified Thai Waveguide Findings (`480×352` AIUI Canvas)

Thai orthography stacks up to **four vertical tiers** around a base consonant: Level `-1` lower vowels (`ุ ู`), Level `0` base consonants (`ก–ฮ`), Level `+1` upper vowels (`ั ิ ี ึ ื ็ ํ`), and Level `+2` tone marks / thanthakhat (`่ ้ ๊ ๋ ์`).

1. **Line-Height Clipping of Level `+2` Tone Marks (`่ ้ ๊ ๋ ์`):**
   - **Risk:** Starter templates using `24px/24px` (`line-height: 1.0–1.25`) clip Level `+2` tone marks at the top boundary and cause inter-line collisions with Level `-1` lower vowels (`ุ ู`).
   - **Guardrail:** Enforce `line-height >= 1.55`, `>= 18px` body text (`>= 16px` secondary to avoid `<= 12px` waveguide bloom), and `>= 6px` top clearance.
2. **Space-Less Thai Wrapping Without CSS `word-break`:**
   - **Risk:** AIUI WXSS omits `word-break`, while Thai prose omits inter-word spaces. Naive character slicing splits multi-codepoint grapheme clusters or breaks decomposed `Sara Am` (`ำ`, `U+0E33` -> `ํ` + `า`).
   - **Guardrail:** Canonical Unicode NFC + `Sara Am` repair (`\u0E4D([\u0E48-\u0E4B]?)\u0E32` -> `$1\u0E33`) paired with `Intl.Segmenter('th', { granularity: 'grapheme' })` wrapping (`0` mid-cluster splits).
3. **`zh-CN` Default Font Stack Fallback Lacks Thai `GSUB`/`GPOS` Tables:**
   - **Risk:** Unconfigured YodaOS-Sprite devices default to `zh-CN` system fonts lacking Thai `mkmk` mark-to-mark positioning and tail-less `ญ`/`ฐ` contextual `GSUB` glyphs.
   - **Guardrail:** Bundle SIL OFL-1.1 `NotoSansThai-Regular.ttf` (`72.8 KB`) and `NotoSansThai-Bold.ttf` (`72.8 KB`) via `app.json.fonts`.

---

## Repository Structure

- [`aiui-thai-companion/`](aiui-thai-companion/) — `aix check`-clean Rokid AIUI agent (`pages/index/index.ink`) with 3 switchable scenes (`01 TRANSLATE`, `02 TRANSIT`, `03 THAI QA`), `1.55` vs `1.15` clipping comparison toggle, and bundled OFL `NotoSansThai` fonts (`LICENSE-OFL.txt`).
- [`thai-waveguide-qa/`](thai-waveguide-qa/) — Pure-Rust Thai Unicode NFC/`Sara Am` analyzer, 4-level tier validator, cluster-safe wrapper, `18/18` QA matrix (`14 PASS`, `4 FAIL` negative probes caught), and HarfBuzz (`rustybuzz`) monochrome-green SVG/PNG renderer.
- [`assets/`](assets/) — Regenerated monochrome-green (`#40FF5E` on `#000000`) optical proof PNGs (`hud_before_after_thai_clipping.png` + `scene1..3`).

---

## Reproducible Verification Commands

### 1. Pure-Rust Thai 4-Level Waveguide QA Suite

```bash
cd thai-waveguide-qa
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --release -- qa
cargo run --release -- bundle --out ./artifacts
```

### 2. Rokid AIUI Companion Static Validation (`Node.js 20+`)

```bash
cd aiui-thai-companion
npx --yes @yodaos-pkg/aix-cli check .
npx --yes @yodaos-pkg/aix-cli show .
npx --yes @yodaos-pkg/aix-cli preview .
```

---

## Licenses

- Code in this repository is licensed under the [MIT License](LICENSE).
- Bundled `NotoSansThai` font files in `aiui-thai-companion/assets/fonts/` and `thai-waveguide-qa/assets/fonts/` are licensed under the SIL Open Font License 1.1 (`aiui-thai-companion/LICENSE-OFL.txt`).
