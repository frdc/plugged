# SPDX-License-Identifier: AGPL-3.0-or-later
"""Regression checks for the offline fork. Run from the repository root."""
from pathlib import Path
import re
import subprocess

root = Path(__file__).resolve().parent.parent


def check(condition, reason):
    if not condition:
        raise SystemExit(reason)


# Check the actual install script before any installer is produced. This fork
# must never interpret data from an older install as an executable or script.
setup = (root / "packaging/windows/plugged.iss").read_text(encoding="utf-8")
check("PrepareToInstall" in setup and "RegKeyExists" in setup, "missing migration guard")
check(not re.search(r"(?i)\b(exec|shellexec|uninstallstring|powershell|cmd\.exe)\b", setup),
      "unsafe helper in setup")
runs = [line for line in setup.splitlines() if line.lower().startswith("filename:")]
check(len(runs) == 1 and runs[0].startswith(r'Filename: "{app}\plugged.exe";')
      and "runasoriginaluser" in runs[0], "unexpected post-install launch")

# Only an explicit device search may open an external URL in the user's browser.
providers = {
    "https://www.google.com/search?q=",
    "https://duckduckgo.com/?q=",
    "https://www.bing.com/search?q=",
    "https://devicehunt.com/search/type/usb/vendor/any/device/any?q=",
}
view = root / "crates/plugged/src/view.rs"
for path in (root / "crates").glob("*/src/**/*.rs"):
    text = path.read_text(encoding="utf-8")
    if path == view:
        check(set(re.findall(r'https?://[^"]+', text)) == providers, "unexpected search destination")
        for prefix in providers:
            check(text.count(prefix) == 1, "duplicate search destination")
            text = text.replace(prefix, "")
        check(text.count("cx.open_url(&url);") == 1 and "search_url(d, self.engine)" in text,
              "unexpected browser action")
        text = text.replace("cx.open_url(&url);", "")
    check(not re.search(r'(?i)https?://|share_fleet_report|fleet_dir:|fetch_latest|install_staged|TcpStream|UdpSocket|TcpListener|reqwest|ureq::|Command::new\("curl', text),
          f"review network access in {path}")
    for line in text.splitlines():
        if ".open_url(" in line:
            check(line.strip() in (r'cx.open_url("ms-settings:bluetooth")',
                                   r'cx.open_url(&format!(r"{dir}\System32\devmgmt.msc"));'),
                  f"unexpected URL action in {path}")

lock = (root / "Cargo.lock").read_text(encoding="utf-8")
for package in ("gpui_http_client", "zed-reqwest", "reqwest", "hyper", "ureq"):
    check(f'name = "{package}"' not in lock, f"HTTP dependency restored: {package}")
# Cargo.lock also includes Metal on macOS and cosmic-text on Linux.
# Check the real Windows tree including proc macros and build scripts.
tree = subprocess.check_output(
    ["cargo", "tree", "--frozen", "--workspace", "--target", "x86_64-pc-windows-msvc",
     "--prefix", "none", "--format", "{p}"], cwd=root, text=True, encoding="utf-8")
packages = {line.split(" ")[0] for line in tree.splitlines()}
for package in ("paste", "proc-macro-error2", "rustybuzz", "ttf-parser"):
    check(package not in packages, f"unmaintained Windows dependency restored: {package}")
print("Offline source and installer checks passed")
