# Playground Keyboard Accessibility Smoke Check

A small, repeatable local Playwright smoke check (scripts/check-keyboard.py) verifying the ViLok playground's basic keyboard-only workflow using only existing tooling and synthetic input.

## Observed Result
- **Browser tested:** Chromium 161.0.8219.4 (via Playwright)
- **Build:** cargo run --bin vilok-web -- playground-build -> playground/dist/ (903,362 bytes total, UI WebAssembly: 841,363 bytes)
- **Tab / Shift+Tab navigation:** 18 tab stops visited across a, button, select, and textarea with no focus traps; Shift+Tab moved focus backward to textarea.
- **Visible focus & labels:** All sampled interactive controls (#exampleSelect / Load example, #checkBtn / Check, #runBtn / Run, #themeBtn / Toggle light or dark theme, #settingsBtn / Settings, GitHub, #findBtn / Find, #copyCodeBtn / Copy) rendered 2px solid focus outlines and readable labels.
- **Keyboard workflow:** Example selection via keyboard (ArrowDown + Enter) selected quiz; synthetic input line entry succeeded; Check (Enter) and Run (Enter) both triggered cleanly.
- **Defects found:** None - no UI/CSS/HTML changes were needed.

## How to Run Locally
    python scripts/check-keyboard.py

Generated playground assets are written to playground/dist/ (kept untracked).

## Scope & Constraints
- No new JavaScript, dependencies, or site redesign.
- Coordinates cleanly with existing scripts/check-browser.py and parity checks (#86).

## Issue & Verification Reference
- Covered in **PR #97** (commit `0f0520e`).
- Verified locally on Windows 11 with Playwright **Chromium 161.0.8219.4**; no UI focus or label defects found.
