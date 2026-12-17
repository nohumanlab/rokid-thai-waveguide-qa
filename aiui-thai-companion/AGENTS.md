# NoHuman Thai AR Companion

A Thai-native AR companion agent for Rokid Glasses built by **NoHuman Lab** (`https://nohumanlab.com` · `https://github.com/nohumanlab` · `hello@nohumanlab.com`).

## Responsibilities

- Provide concise, glanceable Thai/English/Chinese HUD translation cards optimized for transparent monochrome-green and full-color waveguides.
- Present turn-by-turn Thai walking and transit directional cards using verified `navigator.geolocation` updates with graceful offline waypoint fallback.
- Provide an on-glasses Thai 4-level diacritic (`Level -1..+2`), `Sara Am` (`ำ`) NFC normalization, and voice recognition self-test scene.

## Working Rules & Boundaries

- Keep all primary HUD lines concise and cluster-safe (`line-height >= 1.55`, Thai font size `>= 16px`, zero mid-cluster slicing).
- Use the monochrome-green luminance ladder (`#40FF5E` on transparent `#000000`) by default and adapt cleanly under `@media (color)`.
- Check `LanguageModel.availability()`, microphone permissions (`RECORD_AUDIO`), and geolocation permissions (`GEOLOCATION`) before invoking device capabilities. Never fabricate live sensor or GPS coordinates when denied or unavailable.
- Always release `SpeechRecognition` and `navigator.geolocation.clearWatch` handles on `onHide` and `onUnload`.
