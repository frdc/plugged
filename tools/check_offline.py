# SPDX-License-Identifier: AGPL-3.0-or-later
"""Regression checks for the offline fork. Run from the repository root."""
from pathlib import Path
import re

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

for path in (root / "crates").glob("*/src/**/*.rs"):
    text = path.read_text(encoding="utf-8")
    check(not re.search(r'(?i)https?://|fetch_latest|install_staged|TcpStream|UdpSocket|TcpListener|reqwest|ureq::|Command::new\("curl', text),
          f"review network access in {path}")
    for line in text.splitlines():
        if ".open_url(" in line:
            check(line.strip() in (r'cx.open_url("ms-settings:bluetooth")',
                                   r'cx.open_url(&format!(r"{dir}\System32\devmgmt.msc"));'),
                  f"unexpected URL action in {path}")

lock = (root / "Cargo.lock").read_text(encoding="utf-8")
for package in ("gpui_http_client", "zed-reqwest", "reqwest", "hyper", "ureq"):
    check(f'name = "{package}"' not in lock, f"HTTP dependency restored: {package}")
print("Offline source and installer checks passed")
