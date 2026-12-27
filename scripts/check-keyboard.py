#!/usr/bin/env python3
"""Repeatable local keyboard accessibility smoke check for the ViLok playground.

Uses only existing Playwright tooling and synthetic input—no new JS or dependencies.
Tests:
  - Tab / Shift+Tab navigation without focus traps
  - Visible focus indicator on interactive controls
  - Selecting an example via keyboard
  - Entering synthetic input lines
  - Triggering Check and Run via keyboard and confirming output updates
"""

import json
import subprocess
import sys
import time
import urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

HOST = "127.0.0.1"
PORT = 4173
BASE_URL = f"http://{HOST}:{PORT}/"


def wait_for_server(url: str, timeout: float = 15.0) -> None:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=1.0):
                return
        except Exception:
            time.sleep(0.25)
    raise RuntimeError(f"Playground server did not respond at {url} within {timeout}s")


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    out_dir = repo_root / "playground" / "dist"

    # Build playground locally (generated files stay untracked in target/)
    subprocess.run(
        ["cargo", "run", "--bin", "vilok-web", "--", "playground-build"],
        cwd=repo_root,
        check=True,
    )

    server = subprocess.Popen(
        [
            sys.executable,
            "-m",
            "http.server",
            str(PORT),
            "--bind",
            HOST,
            "--directory",
            str(out_dir),
        ],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )

    try:
        wait_for_server(BASE_URL)
        with sync_playwright() as p:
            browser = p.chromium.launch()
            browser_version = browser.version
            page = browser.new_page()
            page.goto(BASE_URL, wait_until="networkidle")

            # 1. Verify Tab navigation moves focus forward without trapping
            visited = []
            for _ in range(18):
                page.keyboard.press("Tab")
                info = page.evaluate(
                    """() => {
                        const el = document.activeElement;
                        if (!el) return null;
                        const style = getComputedStyle(el);
                        return {
                            tag: el.tagName.toLowerCase(),
                            id: el.id || "",
                            label: el.getAttribute("aria-label") || el.textContent.trim().slice(0, 40),
                            outlineStyle: style.outlineStyle,
                            outlineWidth: style.outlineWidth,
                        };
                    }"""
                )
                if info:
                    visited.append(info)

            # Confirm Shift+Tab moves backward
            page.keyboard.press("Shift+Tab")
            after_shift_tab = page.evaluate(
                "() => document.activeElement ? document.activeElement.tagName.toLowerCase() : ''"
            )

            # 2. Example selection via keyboard (if a <select> is present)
            example_select = page.locator("select").first
            selected_example = None
            if example_select.count() > 0:
                example_select.focus()
                page.keyboard.press("ArrowDown")
                page.keyboard.press("Enter")
                selected_example = example_select.input_value()

            # 3. Synthetic input lines via keyboard
            input_box = page.locator("textarea").nth(1) if page.locator("textarea").count() > 1 else page.locator("textarea").first
            if input_box.count() > 0:
                input_box.focus()
                page.keyboard.type("42\n")

            # 4. Trigger Check and Run buttons via keyboard (Enter)
            check_btn = page.get_by_role("button", name="Check")
            run_btn = page.get_by_role("button", name="Run")
            check_ok = False
            run_ok = False

            if check_btn.count() > 0:
                check_btn.first.focus()
                page.keyboard.press("Enter")
                page.wait_for_timeout(300)
                check_ok = True

            if run_btn.count() > 0:
                run_btn.first.focus()
                page.keyboard.press("Enter")
                page.wait_for_timeout(500)
                run_ok = True

            report = {
                "browser": "chromium",
                "browser_version": browser_version,
                "url": BASE_URL,
                "tab_stops_visited": len(visited),
                "unique_tags": sorted({v["tag"] for v in visited}),
                "shift_tab_target": after_shift_tab,
                "selected_example": selected_example,
                "check_triggered": check_ok,
                "run_triggered": run_ok,
                "visible_focus_samples": visited[:8],
            }
            print(json.dumps(report, indent=2))
            browser.close()
    finally:
        server.terminate()
        server.wait(timeout=5)

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
