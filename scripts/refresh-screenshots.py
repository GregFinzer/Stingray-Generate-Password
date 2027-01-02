#!/usr/bin/env python3
"""Render the embedded WebView UI with synthetic IPC data and capture help screenshots.

Requires Playwright and Chromium (or a system Chrome executable). The native
file-save and fatal startup dialogs are unchanged and are not replaced here.
"""
import argparse
import base64
import shutil
import tempfile
import tomllib
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
IMAGES = ROOT / "docs/User/Images"
OPTIONS = dict(length=[15, 20], numbers=[2, 2], specials=[1, 1],
               uppercase=[1, 1024], lowercase=[1, 1024], words=[2, 3],
               symbols="@!$%+/=~", count=100, style="ReadableNonsense",
               number_position="Random", special_position="Random")

def capture(page, output):
    ui = ROOT / "ui"
    html = (ui / "index.html").read_text().replace("/*CSS*/", (ui / "theme.css").read_text())
    logo = base64.b64encode((ROOT / "assets/Icon.png").read_bytes()).decode("ascii")
    html = html.replace("{{LOGO}}", logo)
    html = html.replace("/*JS*/", "window.ipc={postMessage(){}};" + (ui / "app.js").read_text())
    with (ROOT / "Cargo.toml").open("rb") as file:
        version = tomllib.load(file)["package"]["version"]

    def start(theme="Blue", test=False):
        test_menu = '<button data-action="TestErrorDialog">⚠　Test Error Dialog</button>' if test else ""
        page.goto("about:blank")
        page.set_content(html.replace("<!--RUSTROVER-->", test_menu))
        page.evaluate("m => receive(m)", {"preferences": {"options": OPTIONS, "theme": theme}, "version": version})
        assert page.locator("#theme").input_value() == theme

    def shot(name):
        page.screenshot(path=output / f"{name}.png", animations="disabled")

    def item(name, selector, side="left"):
        page.locator(selector).evaluate("""(element, side) => {
            const {left:x, top:y, width:w, height:h} = element.getBoundingClientRect();
            const parent = element.closest('dialog') || document.body;
            const r = parent.getBoundingClientRect();
            const arrow = document.createElement('div');
            arrow.className = 'doc-pointer';
            const [dx,dy,angle] = {left:[-3,h/2,0],right:[w+3,h/2,180],
                up:[w/2,-2,90],down:[w/2,h+2,270]}[side];
            arrow.style.cssText = 'position:absolute;z-index:9999;pointer-events:none;'
                + 'filter:drop-shadow(0 0 1px white);width:45px;height:18px;'
                + 'transform-origin:right center;left:'+(x+dx-r.left-45)+'px;top:'
                +(y+dy-r.top-9)+'px;transform:rotate('+angle+'deg)';
            arrow.innerHTML='<div style="background:#ee1010;width:100%;height:100%;'
                +'clip-path:polygon(0 37%,65% 37%,65% 0,100% 50%,65% 100%,65% 63%,0 63%)"></div>';
            parent.append(arrow);
        }""", side)
        shot(name)
        page.evaluate("document.querySelectorAll('.doc-pointer').forEach(e=>e.remove())")

    for theme in ("Blue", "Dark", "Silver"):
        start(theme)
        shot(theme)
    start()
    item("Theme", "#theme", "down")
    item("Word-Style", "#style", "right")
    for key, label in [("length", "Length"), ("numbers", "Numbers"),
                       ("specials", "Special-Characters"), ("uppercase", "Uppercase-Letters"),
                       ("lowercase", "Lowercase-Letters"), ("words", "Words")]:
        for bound, side in [("Minimum", "left"), ("Maximum", "right")]:
            item(f"{bound}-{label}", f"#{key}{bound}", side)
    for name, selector, side in [
        ("Number-Position", "#number_position", "right"),
        ("Special-Character-Position", "#special_position", "right"),
        ("Valid-Special-Characters", "#symbols", "right"),
        ("Passwords-To-Generate", "#count", "right"),
        ("Check-A-Password", "#candidate", "left"),
        ("File", "summary >> nth=0", "down"),
        ("Help", "summary >> nth=1", "right"),
        ("Reset-Settings", "#reset", "down"),
        ("Generate-Passwords", "#generate", "right"),
    ]:
        item(name, selector, side)
    page.evaluate("receive({output:'Fritalo72@Brenosu',count:1})")
    item("Copy-All", "#copy", "up")
    item("Clear", "[data-action=Clear]", "up")
    item("Check", "#check", "up")

    start()
    page.locator("summary").first.click()
    item("Exit", "[data-action=Exit]", "right")
    page.locator("summary").last.click()
    item("About", "#aboutButton", "right")
    item("Open-Help", "[data-open=Help]", "right")
    item("View-Log-Files", "nav [data-open=Logs]", "right")
    page.locator("#aboutButton").click()
    page.locator("#about img").evaluate("image => image.decode()")
    item("License", "[data-open=License]", "right")
    item("Website", "[data-open=Website]", "right")
    item("Close-About", "#about .ok", "left")

    start(test=True)
    page.locator("summary").last.click()
    item("Test-Error-Dialog", "[data-action=TestErrorDialog]", "right")
    start()
    page.evaluate("receive({operation:'Test Error Dialog',report:'## Test Error Dialog'})")
    for name, selector, side in [
        ("What-Were-You-Doing", "#doing", "left"),
        ("What-Did-You-Expect-To-Happen", "#expected", "left"),
        ("Can-You-Reproduce-The-Error", "#frequency", "left"),
        ("Show-Details", "#toggle", "right"),
        ("Copy-Error-Report", "#copyReport", "left"),
        ("Save-Error-Report", "#saveReport", "down"),
        ("Report-Issue-On-Github", "[data-open=Issues]", "down"),
        ("View-Log-File", "[data-open=Latest]", "down"),
        ("Open-Log-Folder", "#error [data-open=Logs]", "left"),
        ("Close-Error", "#error .ok", "left"),
    ]:
        item(name, selector, side)
    page.locator("#toggle").click()
    item("Hide-Details", "#toggle", "right")

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chrome", default=shutil.which("google-chrome"), help="Chrome executable (optional)")
    args = parser.parse_args()
    # Stage screenshots so a failed capture does not partially replace the documentation.
    with tempfile.TemporaryDirectory() as folder, sync_playwright() as playwright:
        output = Path(folder)
        browser = playwright.chromium.launch(executable_path=args.chrome)
        try:
            page = browser.new_page(viewport={"width": 960, "height": 768}, device_scale_factor=1)
            capture(page, output)
        finally:
            browser.close()
        for image in output.glob("*.png"):
            shutil.copyfile(image, IMAGES / image.name)
        shutil.copyfile(output / "Dark.png", ROOT / "docs/images/Dark-Mode.png")
    for obsolete in ("Light.png", "Dark-Mode.png"):
        (IMAGES / obsolete).unlink(missing_ok=True)
    print("Refreshed all embedded UI screenshots.")

if __name__ == "__main__":
    main()
