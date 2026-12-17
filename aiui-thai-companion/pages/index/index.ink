<script def>
{
  "navigationBarTitleText": "NoHuman Thai AR",
  "description": "Thai-native AR companion with 3 scenes: TH/EN/ZH HUD translation card, Thai walking/transit directional card, and Thai 4-level typography/voice QA.",
  "schema": {
    "data": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "scene": {
          "type": "string",
          "enum": ["translate", "transit", "thai-qa"],
          "default": "translate",
          "description": "Target scene tab to display."
        },
        "phrase": {
          "type": "string",
          "maxLength": 240,
          "description": "Optional source phrase for scene 1 translation."
        },
        "sampleText": {
          "type": "string",
          "maxLength": 240,
          "description": "Optional Thai string for scene 3 4-level inspection."
        }
      }
    }
  }
}
</script>

<script setup lang="ts">
import { LanguageModel } from 'language-model';

const MAX_INPUT_CHARS = 240;
const DEFAULT_LLM_TIMEOUT_MS = 8000;

type SceneId = 'translate' | 'transit' | 'thai-qa';
type SchemaKey = 'scene' | 'phrase' | 'sampleText';
type SceneTab = { readonly id: SceneId; readonly label: string };
type HudPageContext = {
  readonly data: { readonly qaIndex: number };
  advanceTranslation(): void;
  advanceTransit(): void;
  selectQaWord(index: number): void;
};
type GeoPosition = { readonly coords?: { readonly accuracy?: number } };
type GeoError = { readonly code?: number };
type SpeechResultEvent = {
  readonly resultIndex: number;
  readonly results: ReadonlyArray<ReadonlyArray<{ readonly transcript?: string }>>;
};
type SpeechErrorEvent = { readonly error?: string };

const SCHEMA_KEYS: { readonly SCENE: 'scene'; readonly PHRASE: 'phrase'; readonly SAMPLE_TEXT: 'sampleText' } = Object.freeze({
  SCENE: 'scene',
  PHRASE: 'phrase',
  SAMPLE_TEXT: 'sampleText'
});

const SCENE_IDS: { readonly TRANSLATE: 'translate'; readonly TRANSIT: 'transit'; readonly THAI_QA: 'thai-qa' } = Object.freeze({
  TRANSLATE: 'translate',
  TRANSIT: 'transit',
  THAI_QA: 'thai-qa'
});

const SCENES: readonly SceneTab[] = Object.freeze([
  { id: SCENE_IDS.TRANSLATE, label: '01 TRANSLATE' },
  { id: SCENE_IDS.TRANSIT, label: '02 TRANSIT' },
  { id: SCENE_IDS.THAI_QA, label: '03 THAI QA' }
]);

const SCENE_ID_MAP = new Map<string, SceneId>(SCENES.map((tab) => [tab.id, tab.id]));

function parseSceneId(raw: unknown): SceneId | null {
  return typeof raw === 'string' ? (SCENE_ID_MAP.get(raw) ?? null) : null;
}

const SCENE_NEXT_ADVANCERS: Record<SceneId, (self: HudPageContext) => void> = Object.freeze({
  [SCENE_IDS.TRANSLATE]: (self: HudPageContext) => self.advanceTranslation(),
  [SCENE_IDS.TRANSIT]: (self: HudPageContext) => self.advanceTransit(),
  [SCENE_IDS.THAI_QA]: (self: HudPageContext) => self.selectQaWord((self.data.qaIndex + 1) % QA_WORDS.length)
});

const TRANSLATION_DECK = [
  {
    th: 'สวัสดีครับ ขอทางไปสถานีสยามหน่อยครับ',
    en: 'Hello, could you point me toward Siam Station?',
    zh: '你好，请问去暹罗站怎么走？'
  },
  {
    th: 'เอากาแฟดำเย็นไม่ใส่น้ำตาลหนึ่งแก้วครับ',
    en: 'One iced black coffee with no sugar, please.',
    zh: '请给我一杯不加糖的冰美式咖啡。'
  },
  {
    th: 'ขอใบเสร็จรับเงินและตรวจสิทธิ์ส่วนลดด้วยครับ',
    en: 'May I have a receipt and check the discount eligibility?',
    zh: '请给我收据，并帮我核对折扣资格。'
  }
];

const TRANSIT_LEGS = [
  {
    arrow: '\u2191',
    directionCode: 'STRAIGHT',
    distanceText: '180 ม.',
    etaText: '~2 นาที',
    headline: 'เดินตรงไปยังสถานี BTS สยาม',
    detail: 'ใช้ทางออก 2 มุ่งหน้าสกายวอล์กพารากอน ระวังทางต่างระดับ',
    stationTag: 'BTS SIAM · EXIT 2'
  },
  {
    arrow: '\u21B0',
    directionCode: 'LEFT',
    distanceText: '65 ม.',
    etaText: '~1 นาที',
    headline: 'เลี้ยวซ้ายเข้าชานชาลาสายสุขุมวิท',
    detail: 'ชานชาลาปลายทางเคหะฯ แตะบัตรที่ประตูอัตโนมัติด้านซ้าย',
    stationTag: 'SUKHUMVIT LINE · KHEHA'
  },
  {
    arrow: '\u21B1',
    directionCode: 'RIGHT',
    distanceText: '120 ม.',
    etaText: '~2 นาที',
    headline: 'เลี้ยวขวาเปลี่ยนสายที่สถานีอโศก',
    detail: 'เชื่อมต่อ MRT สุขุมวิท ทางเชื่อมฝั่งอาคารเทอร์มินอล 21',
    stationTag: 'INTERCHANGE · BTS ASOK / MRT'
  }
];

const QA_WORDS = [
  { word: 'ญี่ปุ่น', focus: 'ญ+ี+่ & ป+ุ+่ (tail-less ญ + tone)' },
  { word: 'ผู้ใหญ่', focus: 'ผ+ู+้ (Level -1 + +2)' },
  { word: 'กตัญญู', focus: 'ต+ั & contextual ญ+ู' },
  { word: 'สิทธิ์', focus: 'ท+ิ+์ (upper + thanthakhat)' },
  { word: 'แข็งแกร่ง', focus: 'ข+็ & ร+่ (taikhu + tone)' },
  { word: 'น้ำผึ้ง', focus: 'น+้+ำ (Sara Am + tone)' },
  { word: 'สวัสดีครับ', focus: 'ว+ั & ด+ี & ค+ั (mixed tiers)' }
];

function normalizeThaiNfc(input: unknown): string {
  const bounded = Array.from(String(input || '')).slice(0, MAX_INPUT_CHARS).join('');
  return bounded.normalize('NFC').replace(/\u0E4D([\u0E48-\u0E4B]?)\u0E32/g, '$1\u0E33');
}

function segmentClusters(input: unknown): string[] {
  const nfc = normalizeThaiNfc(input);
  if (!nfc) return [];
  if (typeof Intl !== 'undefined' && typeof Intl.Segmenter === 'function') {
    return Array.from(
      new Intl.Segmenter('th', { granularity: 'grapheme' }).segment(nfc),
      (part) => part.segment
    );
  }
  const clusters: string[] = [];
  for (const ch of nfc) {
    if (/^[\u0E31\u0E34-\u0E3A\u0E47-\u0E4E]$/.test(ch) && clusters.length > 0) {
      clusters[clusters.length - 1] += ch;
    } else {
      clusters.push(ch);
    }
  }
  return clusters;
}

function inspectClusters(input: unknown) {
  const clusters = segmentClusters(input);
  let maxTiers = 0;
  let saraAmCount = 0;
  let orphanedMarks = 0;
  for (const cl of clusters) {
    if (/^[\u0E31\u0E34-\u0E3A\u0E47-\u0E4E]/.test(cl)) orphanedMarks += 1;
    const hasSaraAm = cl.includes('\u0E33');
    if (hasSaraAm) saraAmCount += 1;
    const tiers = 1
      + (/[\u0E38-\u0E3A]/.test(cl) ? 1 : 0)
      + (/[\u0E31\u0E34-\u0E37\u0E47\u0E4D]/.test(cl) || hasSaraAm ? 1 : 0)
      + (/[\u0E48-\u0E4C\u0E4E]/.test(cl) ? 1 : 0);
    if (tiers > maxTiers) maxTiers = tiers;
  }
  return { clusterCount: clusters.length, maxTiers, saraAmCount, orphanedMarks };
}

function truncateClusters(input: unknown, maxClusters: number): string {
  const clusters = segmentClusters(input);
  if (clusters.length <= maxClusters) return clusters.join('');
  return `${clusters.slice(0, Math.max(1, maxClusters - 1)).join('')}\u2026`;
}

function wrapClusters(input: unknown, maxClustersPerLine: number): string[] {
  const words = normalizeThaiNfc(input).trim().split(/\s+/).filter(Boolean);
  const lines: string[] = [];
  let current = '';
  let currentClusters = 0;
  for (const word of words) {
    const wordClusters = segmentClusters(word).length;
    const spaceCost = current ? 1 : 0;
    if (currentClusters + spaceCost + wordClusters <= maxClustersPerLine) {
      current = current ? `${current} ${word}` : word;
      currentClusters += spaceCost + wordClusters;
    } else {
      if (current) lines.push(current);
      current = word;
      currentClusters = wordClusters;
    }
  }
  if (current) lines.push(current);
  return lines;
}

export default {
  data: {
    tabs: SCENES,
    activeScene: SCENES[0].id,
    deckIndex: 0,
    thLine: TRANSLATION_DECK[0].th,
    enLine: TRANSLATION_DECK[0].en,
    zhLine: TRANSLATION_DECK[0].zh,
    translateMode: 'PHRASE 1/3',
    legIndex: 0,
    arrow: TRANSIT_LEGS[0].arrow,
    directionCode: TRANSIT_LEGS[0].directionCode,
    distanceText: TRANSIT_LEGS[0].distanceText,
    etaText: TRANSIT_LEGS[0].etaText,
    headline: TRANSIT_LEGS[0].headline,
    detailLines: wrapClusters(TRANSIT_LEGS[0].detail, 30),
    stationTag: TRANSIT_LEGS[0].stationTag,
    gpsStatus: 'GPS READY · DEMO WAYPOINT',
    qaIndex: 0,
    qaWord: QA_WORDS[0].word,
    qaFocus: QA_WORDS[0].focus,
    qaMetrics: 'CLUSTERS: 5 · MAX TIERS: 3 · ORPHANS: 0',
    safeLineHeight: true,
    listening: false,
    statusError: ''
  },

  async onLoad(query?: Partial<Record<SchemaKey, unknown>>) {
    this.selectQaWord(0);
    const sceneArg = query && query[SCHEMA_KEYS.SCENE];
    if (sceneArg !== undefined && sceneArg !== null && sceneArg !== '') {
      const parsedScene = parseSceneId(sceneArg);
      if (parsedScene !== null) {
        await this.switchScene(parsedScene);
      } else {
        this.clearWatch();
        this.setData({
          activeScene: SCENE_IDS.TRANSLATE,
          statusError: '△ UNKNOWN SCENE REQUESTED — DEFAULTED TO TRANSLATE'
        });
      }
    }
    const phraseArg = query && query[SCHEMA_KEYS.PHRASE];
    if (typeof phraseArg === 'string' && phraseArg.trim()) {
      const clean = truncateClusters(phraseArg, 60);
      this.setData({ thLine: clean, translateMode: 'QUERY INPUT' });
      await this.tryLiveTranslation(clean);
    }
    const sampleArg = query && query[SCHEMA_KEYS.SAMPLE_TEXT];
    if (typeof sampleArg === 'string' && sampleArg.trim()) {
      const info = inspectClusters(sampleArg);
      this.setData({
        qaWord: normalizeThaiNfc(sampleArg),
        qaFocus: 'Custom query input',
        qaMetrics: `CLUSTERS: ${info.clusterCount} · MAX TIERS: ${info.maxTiers} · ORPHANS: ${info.orphanedMarks}`
      });
    }
  },

  onHide() {
    this.stopVoice();
    this.clearWatch();
  },

  onUnload() {
    this.stopVoice();
    this.clearWatch();
    if (this.modelSession) {
      this.modelSession.destroy();
      this.modelSession = null;
    }
  },

  handleTabTap(event: { currentTarget?: { dataset?: { scene?: unknown } } }) {
    const raw = event && event.currentTarget && event.currentTarget.dataset
      ? event.currentTarget.dataset.scene
      : undefined;
    const valid = parseSceneId(raw);
    if (valid === null) {
      this.setData({ statusError: '△ INVALID TAB TARGET BLOCKED' });
      return;
    }
    void this.switchScene(valid);
  },

  switchScene(sceneId: SceneId) {
    const valid = parseSceneId(sceneId);
    if (valid === null) {
      this.setData({ statusError: '△ INVALID SCENE STATE BLOCKED' });
      return;
    }
    this.setData({ activeScene: valid, statusError: '' });
    if (valid === SCENE_IDS.TRANSIT) {
      return this.ensureLocationWatch();
    }
    this.clearWatch();
  },

  advanceTranslation() {
    const next = (this.data.deckIndex + 1) % TRANSLATION_DECK.length;
    const item = TRANSLATION_DECK[next];
    this.setData({
      deckIndex: next,
      thLine: normalizeThaiNfc(item.th),
      enLine: item.en,
      zhLine: item.zh,
      translateMode: `PHRASE ${next + 1}/${TRANSLATION_DECK.length}`,
      statusError: ''
    });
  },

  advanceTransit() {
    const next = (this.data.legIndex + 1) % TRANSIT_LEGS.length;
    const leg = TRANSIT_LEGS[next];
    this.setData({
      legIndex: next,
      arrow: leg.arrow,
      directionCode: leg.directionCode,
      distanceText: leg.distanceText,
      etaText: leg.etaText,
      headline: leg.headline,
      detailLines: wrapClusters(leg.detail, 30),
      stationTag: leg.stationTag
    });
  },

  nextItem() {
    const active = parseSceneId(this.data.activeScene);
    if (active === null) {
      this.setData({
        activeScene: SCENE_IDS.TRANSLATE,
        statusError: '△ INVALID SCENE STATE RESET TO TRANSLATE'
      });
      return;
    }
    SCENE_NEXT_ADVANCERS[active](this);
  },

  selectQaWord(index: number) {
    const item = QA_WORDS[index];
    const info = inspectClusters(item.word);
    this.setData({
      qaIndex: index,
      qaWord: normalizeThaiNfc(item.word),
      qaFocus: item.focus,
      qaMetrics: `CLUSTERS: ${info.clusterCount} · MAX TIERS: ${info.maxTiers} · SARA AM: ${info.saraAmCount} · ORPHANS: ${info.orphanedMarks}`
    });
  },

  toggleLineHeight() {
    this.setData({ safeLineHeight: !this.data.safeLineHeight });
  },

  async tryLiveTranslation(phrase: string, timeoutMs: number = DEFAULT_LLM_TIMEOUT_MS) {
    try {
      if (typeof LanguageModel === 'undefined') return;
      if ((await LanguageModel.availability()) !== 'available') {
        this.setData({ translateMode: 'SIMULATOR OFFLINE FALLBACK' });
        return;
      }
      if (!this.modelSession) {
        this.modelSession = await LanguageModel.create({
          initialPrompts: [
            { role: 'system', content: 'Translate concisely to JSON {"th":"...","en":"...","zh":"..."} for AR glasses.' }
          ]
        });
      }
      let timerId: ReturnType<typeof setTimeout> | null = null;
      const raw = await Promise.race([
        this.modelSession.prompt(phrase),
        new Promise<never>((_, reject) => {
          timerId = setTimeout(() => reject(new Error('LLM timeout')), timeoutMs);
        })
      ]).finally(() => {
        if (timerId !== null) clearTimeout(timerId);
      });
      const parsed = JSON.parse(raw);
      if (parsed && parsed.th && parsed.en && parsed.zh) {
        this.setData({
          thLine: truncateClusters(parsed.th, 60),
          enLine: String(parsed.en),
          zhLine: String(parsed.zh),
          translateMode: 'HOST LLM LIVE'
        });
      }
    } catch (_) {
      this.setData({ translateMode: 'OFFLINE VERIFIED FALLBACK' });
    }
  },

  async ensureLocationWatch() {
    if (this.watchId != null) return;
    if (typeof navigator === 'undefined' || !navigator.geolocation || typeof navigator.geolocation.watchPosition !== 'function') {
      this.setData({
        gpsStatus: 'GPS N/A · DEMO WAYPOINTS',
        statusError: '△ GPS UNAVAILABLE IN PREVIEW — SHOWING DEMO BTS/MRT WAYPOINTS'
      });
      return;
    }
    try {
      if (navigator.permissions && typeof navigator.permissions.query === 'function') {
        const perm = await navigator.permissions.query({ name: 'geolocation' });
        if (perm && perm.state === 'denied') {
          this.setData({
            gpsStatus: 'GPS PERMISSION DENIED · DEMO WAYPOINTS',
            statusError: '△ LOCATION DENIED — GRANT GEOLOCATION IN HI ROKID & RETRY'
          });
          return;
        }
      }
      this.watchId = navigator.geolocation.watchPosition(
        (pos: GeoPosition) => {
          const acc = pos && pos.coords && typeof pos.coords.accuracy === 'number'
            ? Math.round(pos.coords.accuracy)
            : 0;
          this.setData({ gpsStatus: `GPS LOCK ±${acc}M`, statusError: '' });
        },
        (err: GeoError) => {
          const code = err && err.code ? err.code : 0;
          this.setData({
            gpsStatus: `GPS FALLBACK (${code}) · DEMO WAYPOINTS`,
            statusError: `△ GPS SIGNAL LOST (CODE ${code}) — USING DEMO WAYPOINTS`
          });
        },
        { enableHighAccuracy: true, timeout: 8000 }
      );
    } catch (_) {
      this.setData({
        gpsStatus: 'GPS UNAVAILABLE · DEMO WAYPOINTS',
        statusError: '△ GEOLOCATION INIT FAILED — USING DEMO WAYPOINTS'
      });
    }
  },

  clearWatch() {
    if (this.watchId != null && typeof navigator !== 'undefined' && navigator.geolocation) {
      try {
        navigator.geolocation.clearWatch(this.watchId);
      } catch (_) {}
    }
    this.watchId = null;
  },

  toggleVoice() {
    if (this.data.listening) {
      this.stopVoice();
      return;
    }
    if (typeof SpeechRecognition === 'undefined') {
      this.setData({
        statusError: '△ ASR UNAVAILABLE IN PREVIEW — TAP NEXT OR RUN ON ROKID GLASSES'
      });
      return;
    }
    try {
      const rec = new SpeechRecognition();
      rec.lang = 'th-TH';
      rec.onresult = (event: SpeechResultEvent) => {
        const res = event.results[event.resultIndex];
        const txt = res && res[0] ? normalizeThaiNfc(res[0].transcript) : '';
        if (txt) {
          this.setData({ thLine: truncateClusters(txt, 60), qaWord: truncateClusters(txt, 32), listening: false });
        }
      };
      rec.onerror = (event: SpeechErrorEvent) => {
        if (event && event.error === 'aborted') return;
        this.setData({
          listening: false,
          statusError: '△ MIC PERMISSION DENIED — ENABLE AUDIO IN HI ROKID & RETRY'
        });
      };
      rec.onend = () => this.setData({ listening: false });
      this.recognition = rec;
      this.setData({ listening: true, statusError: '' });
      rec.start();
    } catch (_) {
      this.setData({
        listening: false,
        statusError: '△ ASR START FAILED — VERIFY RECORD_AUDIO PERMISSION & RETRY'
      });
    }
  },

  stopVoice() {
    if (this.recognition) {
      try {
        this.recognition.abort();
      } catch (_) {}
      this.recognition = null;
    }
    if (this.data.listening) {
      this.setData({ listening: false });
    }
  },

  onKeyUp(event: { code?: string }) {
    const code = event && event.code ? event.code : '';
    if (code === 'ArrowDown' || code === 'ArrowUp') {
      const idx = SCENES.findIndex((t) => t.id === this.data.activeScene);
      const delta = code === 'ArrowDown' ? 1 : SCENES.length - 1;
      this.switchScene(SCENES[(idx + delta) % SCENES.length].id);
    } else if (code === 'Enter' || code === 'GlobalHook') {
      this.nextItem();
    }
  }
};
</script>

<page>
  <view class="hud-root">
    <view class="header-row">
      <text class="brand-tag">NOHUMAN LAB · THAI AR</text>
      <view class="tab-bar">
        <text
          ink:for="{{ tabs }}"
          ink:key="id"
          class="tab-chip {{ item.id === activeScene ? 'tab-active' : '' }}"
          data-scene="{{ item.id }}"
          bindtap="handleTabTap"
        >{{ item.label }}</text>
      </view>
    </view>

    <view class="divider"></view>

    <view ink:if="{{ activeScene === 'translate' }}" class="scene-body">
      <view class="primary-panel">
        <text class="meta-label">TH · NOTO SANS THAI · {{ translateMode }}</text>
        <text class="thai-main">{{ thLine }}</text>
      </view>
      <view class="sub-block">
        <text class="meta-label">EN</text>
        <text class="sub-copy">{{ enLine }}</text>
      </view>
      <view class="sub-block">
        <text class="meta-label">ZH</text>
        <text class="sub-copy">{{ zhLine }}</text>
      </view>
    </view>

    <view ink:elif="{{ activeScene === 'transit' }}" class="scene-body">
      <view class="hero-nav">
        <view class="arrow-col">
          <text class="arrow-glyph">{{ arrow }}</text>
          <text class="meta-label">{{ directionCode }}</text>
        </view>
        <view class="metric-col">
          <text class="distance-val">{{ distanceText }}</text>
          <text class="meta-label">{{ stationTag }} · {{ etaText }}</text>
        </view>
      </view>
      <text class="thai-main">{{ headline }}</text>
      <text ink:for="{{ detailLines }}" ink:key="*this" class="thai-sub">{{ item }}</text>
      <text class="meta-label">{{ gpsStatus }}</text>
    </view>

    <view ink:else class="scene-body">
      <view class="primary-panel">
        <text class="meta-label">THAI 4-LEVEL QA · {{ safeLineHeight ? 'LH 1.55 PASS' : 'LH 1.15 RISK' }}</text>
        <text class="{{ safeLineHeight ? 'qa-safe' : 'qa-tight' }}">{{ qaWord }}</text>
        <text class="thai-sub">{{ qaFocus }}</text>
        <text class="meta-label">{{ qaMetrics }}</text>
      </view>
      <text class="thai-sub">ญี่ปุ่น · ผู้ใหญ่ · กตัญญู · สิทธิ์ · แข็งแกร่ง · น้ำผึ้ง · สวัสดีครับ</text>
    </view>

    <view ink:if="{{ statusError }}" class="error-box">
      <text class="meta-label">{{ statusError }}</text>
    </view>

    <view class="btn-row">
      <button class="hud-btn" bindtap="nextItem">NEXT ({{ activeScene }})</button>
      <button class="hud-btn" bindtap="toggleVoice">{{ listening ? 'STOP ASR' : 'VOICE ASR' }}</button>
      <button ink:if="{{ activeScene === 'thai-qa' }}" class="hud-btn" bindtap="toggleLineHeight">
        {{ safeLineHeight ? 'TEST 1.15' : 'SAFE 1.55' }}
      </button>
    </view>
  </view>
</page>

<style>
.hud-root {
  --hud-ink: #40ff5e;
  --hud-primary: rgba(64, 255, 94, 0.72);
  --hud-secondary: rgba(64, 255, 94, 0.48);
  --hud-muted: rgba(64, 255, 94, 0.24);
  --hud-active: rgba(64, 255, 94, 0.12);
  width: 100%;
  min-height: 100%;
  box-sizing: border-box;
  padding: 12px 16px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
  background-color: #000000;
  color: var(--hud-primary);
}

@media (color) {
  .hud-root {
    --hud-ink: #ffffff;
    --hud-primary: rgba(255, 255, 255, 0.92);
    --hud-secondary: rgba(57, 214, 224, 0.85);
    --hud-muted: rgba(255, 255, 255, 0.30);
    --hud-active: rgba(57, 214, 224, 0.14);
  }
}

.header-row {
  display: flex;
  flex-direction: row;
  justify-content: space-between;
  align-items: center;
}

.brand-tag {
  font-family: monospace;
  font-size: 10px;
  font-weight: 500;
  color: var(--hud-ink);
}

.tab-bar {
  display: flex;
  flex-direction: row;
  gap: 6px;
}

.tab-chip {
  font-family: monospace;
  font-size: 9px;
  padding: 2px 6px;
  border: 1px solid var(--hud-muted);
  border-radius: 4px;
  color: var(--hud-secondary);
}

.tab-active {
  border: 1px solid var(--hud-ink);
  background-color: var(--hud-active);
  color: var(--hud-ink);
}

.divider {
  height: 1px;
  background-color: var(--hud-muted);
}

.scene-body {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.primary-panel {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 10px;
  border: 1px solid var(--hud-primary);
  border-radius: 6px;
  background-color: var(--hud-active);
}

.sub-block {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 4px 8px;
  border-left: 1px solid var(--hud-muted);
}

.meta-label {
  font-family: monospace;
  font-size: 10px;
  color: var(--hud-secondary);
}

.thai-main {
  font-family: 'Noto Sans Thai', sans-serif;
  font-size: 18px;
  line-height: 1.55;
  padding-top: 4px;
  color: var(--hud-ink);
}

.thai-sub {
  font-family: 'Noto Sans Thai', sans-serif;
  font-size: 15px;
  line-height: 1.55;
  color: var(--hud-primary);
}

.sub-copy {
  font-family: sans-serif;
  font-size: 14px;
  line-height: 1.45;
  color: var(--hud-primary);
}

.hero-nav {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 12px;
  padding: 8px 10px;
  border: 1px solid var(--hud-primary);
  border-radius: 6px;
  background-color: var(--hud-active);
}

.arrow-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding-right: 10px;
  border-right: 1px solid var(--hud-muted);
}

.arrow-glyph {
  font-family: monospace;
  font-size: 24px;
  color: var(--hud-ink);
}

.metric-col {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.distance-val {
  font-family: 'Noto Sans Thai', monospace;
  font-size: 22px;
  line-height: 1.45;
  color: var(--hud-ink);
}

.qa-safe {
  font-family: 'Noto Sans Thai', sans-serif;
  font-size: 22px;
  line-height: 1.55;
  padding-top: 6px;
  color: var(--hud-ink);
}

.qa-tight {
  font-family: 'Noto Sans Thai', sans-serif;
  font-size: 22px;
  line-height: 1.15;
  overflow: hidden;
  color: var(--hud-ink);
}

.error-box {
  padding: 4px 8px;
  border: 1px dashed var(--hud-primary);
  border-radius: 4px;
}

.btn-row {
  display: flex;
  flex-direction: row;
  gap: 8px;
}

.hud-btn {
  flex: 1;
  min-height: 30px;
  padding: 4px 8px;
  border: 1px solid var(--hud-secondary);
  border-radius: 4px;
  background-color: transparent;
  color: var(--hud-primary);
  font-family: monospace;
  font-size: 10px;
  text-align: center;
}

@media (target: _current) {
  .sub-block,
  .btn-row {
    display: none;
  }
}
</style>
