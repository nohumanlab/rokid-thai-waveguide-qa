# NoHuman Thai AR Companion (`aiui-thai-companion`)

**Organization:** NoHuman Lab (`https://nohumanlab.com` · `https://github.com/nohumanlab` · `hello@nohumanlab.com`)

A zero-leak public Rokid AIUI agent prototype demonstrating Thai-native AR UX and 4-level Thai waveguide typography safety across three switchable scenes inside `pages/index/index.ink`:

1. **Scene 1 (`01 TRANSLATE` / `?scene=translate`)** — Concise Thai / English / Chinese HUD translation card (`LanguageModel` live hook with verified offline fallback, `SpeechRecognition` voice capture, monochrome-green & full-color `@media` styling, `_current` compact card adaptation).
2. **Scene 2 (`02 TRANSIT` / `?scene=transit`)** — Thai walking and Bangkok BTS/MRT transit directional card (`navigator.permissions` pre-check + `navigator.geolocation.watchPosition` with `clearWatch` lifecycle cleanup and verified offline waypoint fallback).
3. **Scene 3 (`03 THAI QA` / `?scene=thai-qa`)** — Interactive Thai 4-level diacritic (`ญี่ปุ่น`, `ผู้ใหญ่`, `กตัญญู`, `สิทธิ์`, `แข็งแกร่ง`, `น้ำผึ้ง`, `สวัสดีครับ`) and `th-TH` voice recognition self-test scene, including a live `line-height: 1.55` vs `1.15` clipping comparison toggle.

---

## Bundled Thai Font & Waveguide Protections

- Bundles SIL OFL-1.1 **`NotoSansThai-Regular.ttf`** (`72.8 KB`) and **`NotoSansThai-Bold.ttf`** (`72.8 KB`) in `assets/fonts/` and registers both in `app.json.fonts` so YodaOS-Sprite devices do not fall back to a non-Thai system font.
- Enforces `line-height: 1.55` and `>= 16px` Thai text sizing (`18px`–`24px` primary) to prevent Level +2 tone mark (`่ ้ ๊ ๋ ์`) clipping and optical waveguide bloom.
- Uses Unicode NFC + `Sara Am` (`ำ`) repair and `Intl.Segmenter` grapheme-cluster-safe wrapping/truncation inside self-contained `.ink` SFC pages (`pages/*/index.ink`), paired with the Pure-Rust QA harness (`../thai-waveguide-qa/`).

---

## Running Locally with `@yodaos-pkg/aix-cli`

Requires **Node.js 20+**:

```bash
cd aiui-thai-companion

# 1. Run static AIX validation (app.json, .ink, WXSS/script syntax, schemas)
npx --yes @yodaos-pkg/aix-cli check .

# 2. Inspect effective Agent Definition JSON
npx --yes @yodaos-pkg/aix-cli show .

# 3. Package .aix artifact locally
npx --yes @yodaos-pkg/aix-cli pack . -o nohumanlab-thai-companion.aix

# 4. Launch local browser simulator preview (blank = 480x352, current = 448x150)
npx --yes @yodaos-pkg/aix-cli preview .
```

To export a standalone static preview HTML without starting a server:

```bash
npx --yes @yodaos-pkg/aix-cli preview . --html-out ./preview.html
```

---

## Running in AIUI Studio Global (Account Required)

1. Sign in to **AIUI Studio Global** (`https://aiui-global.rokid.com/`) with a Rokid developer account.
2. Choose **Local Import** and select the `aiui-thai-companion/` directory (or import from GitHub once published).
3. Open **Preview** to simulate temple navigation (`ArrowUp` / `ArrowDown` / `Enter`), voice wakeup, and lighting backgrounds against the `480×352` canvas.
4. For physical Rokid Glasses testing:
   - Via Studio: **Build & Review** -> upload package -> **Hi Rokid** app -> *Settings → Developer Options → AIUI → Update glasses resource*.
   - Via CLI over ADB: `aix install .` and `aix launch-page . pages/index/index`.

> **Simulator Limitation Note:** Desktop `aix preview` simulates layout, temple key codes, and navigation cleanly, whereas `LanguageModel`, `SpeechRecognition`, and `GEOLOCATION` require host runtime services or physical Rokid Glasses hardware and gracefully fall back to verified offline demo data locally.
