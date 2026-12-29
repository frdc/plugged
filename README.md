<p align="center">
  <img src="assets/brand/png/plugged-256.png" width="128" height="128" alt="Plugged app icon">
</p>

<h1 align="center">Plugged</h1>

<p align="center"><b>See what's plugged into your computer, how it's connected, and whether it runs at full speed.</b><br>
A small, fast, native hardware inspector for Windows, macOS and Linux, written in Rust with GPUI.</p>

<p align="center">
  <img src="docs/screenshots/main-dark-cards.png" width="900" alt="Plugged main window in the dark theme: KPI tiles, filter chips, port cards with lane bars, and the detail panel for a sound card with a Windows problem code">
</p>

> [!NOTE]
> This is the offline fork of TriptoAfsin/plugged. Screenshots may show older controls. Build from this repository to get the offline version. Device reading works on Windows, macOS and Linux; Windows has the most detail so far. The screenshots are of the real app on a Windows desktop. The plan is in [SPECIFICATION.md](SPECIFICATION.md) and the look in [DESIGN.md](DESIGN.md).

## Why

Device Manager lists your hardware but never tells you that your 10 Gbps SSD is stuck at 5 Gbps because of the port it's in, that your NVMe drive sits in a PCIe 3.0 slot, or that your external drive keeps dropping out. Plugged puts every device next to the link it's actually using, and says in one plain sentence what's wrong and what to try.

## What it shows

- **Memory**: each RAM stick with its size, DDR type, slot and channel, part number, and the speed it runs at against what it's rated for (MT/s and memory clock), plus slots used and peak bandwidth. Memory left at its DDR generation's base speed gets a note about XMP and EXPO.
- **Every device, grouped by connection or by kind**: USB, PCIe, NVMe and SATA storage, Bluetooth, displays, audio. Mice, keyboards, controllers, monitors, speakers, headsets, webcams and printers included. Virtual and software devices are hidden unless you ask for them.
- **Running at vs capable of** for every link: USB 1.1 to USB4, PCIe generation and lane width, SATA, display refresh rates (a monitor left at 60 Hz that can do 144 is flagged), Bluetooth codec and battery where the system reports them. Links that slow down on purpose when idle (graphics cards, Wi-Fi) get a note, not a warning.
- **A KPI strip** at the top: devices, how many run at full speed, slow links, dropouts, missing drivers. Click one to see the issues behind it.
- **Drive dropouts**: drives that disconnect and come back on their own, counted with times.
- **Bottlenecks explained**: which part limits the speed (port, hub, slot or device), in one sentence.
- **Free ports**: the USB ports, PCIe and M.2 slots and SATA ports with nothing plugged in, as a card and as a filter (Filter › Free ports).
- **Scan for hardware changes** (F5), plus live updates whenever something is plugged in or removed.
- **Board view**: which devices get PCIe lanes from the CPU and which share the chipset's link, the board's PCIe and M.2 slots, and whether each device is on the back panel, the front panel or the board itself, with an optional drawing of the board.
- **Network links**: each wired and Wi-Fi adapter's negotiated speed, duplex and error counters, and Wi-Fi channel, band, standard and signal. A gigabit adapter stuck at 100 Mbps, a half-duplex link or errors piling up become issues with what to check (the cable, the switch port).
- **Drive health**: what each drive says about itself (Healthy, Warning, Failing), with temperature, wear and hours of use where the system shows them.
- **Log**: every connect, disconnect, dropout, speed change and scan for the last 30 days.
- **Leftovers** (Windows): devices Windows remembers that aren't connected, paired Bluetooth devices that aren't connected, and old driver packages, each marked safe, careful or leave alone, with the command to remove it yourself.
- **Safe eject** for drives, **notifications** for dropouts and new problems, **rename** devices, **export** a Markdown, JSON or CSV report, and a find box that understands `bus:usb is:slow speed:<5g`.
- **The `plugged` command**: the same data in a terminal, for scripts, cron and headless machines.
- **Tray icon** with a dot while there are problems. Click it to open the window; right-click for a menu with the issues, recently connected devices, Scan, Settings and the MCP server's status.
- **For AI agents**: `plugged mcp`, a read-only MCP server you turn on in Settings › AI agents, and a skill file for agents that use a shell.
- **Command palette** (Ctrl+K), a **tree view** of controller › port › device, **Back and Forward** (Alt+← and Alt+→, or the mouse's side buttons), six **accent colours**, and **Settings** (Ctrl+,).

<table>
  <tr>
    <td><img src="docs/screenshots/main-light-cards.png" alt="Main window, light theme, cards view"></td>
    <td><img src="docs/screenshots/main-dark-table.png" alt="Main window, dark theme, table view: running speed against rated speed for every device"></td>
  </tr>
  <tr>
    <td align="center">Cards, light</td>
    <td align="center">Table, dark</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/main-light-table.png" alt="Main window, light theme, table view"></td>
    <td><img src="docs/screenshots/main-dark-issues.png" alt="Main window, dark theme, Issues tab listing a problem code and four NVMe drives and a Wi-Fi card on narrow PCIe links"></td>
  </tr>
  <tr>
    <td align="center">Table, light</td>
    <td align="center">Issues, dark</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/board-dark-lanes.png" alt="Board view, dark theme, lane map: the CPU's lanes to the graphics card and two NVMe drives, and six devices sharing the chipset's PCIe 4.0 x4 link"></td>
    <td><img src="docs/screenshots/board-dark-placement.png" alt="Board view, dark theme, placement: devices on the back panel, the front panel and on the board"></td>
  </tr>
  <tr>
    <td align="center">Board: lane map</td>
    <td align="center">Board: placement</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/board-light-drawing.png" alt="Board view, light theme, drawing of the board with the back panel, CPU, memory, PCIe and M.2 slots, SATA and the chipset"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">Board: drawing, light</td>
  </tr>
</table>

<p align="center">
  <img src="docs/screenshots/tray-menu.png" width="420" alt="Tray menu, opened with a right-click on Plugged's tray icon: the device count, four issues with coloured dots, recently connected earbuds, Turn on MCP server, Open Plugged, Scan for hardware changes, Settings and Quit">
</p>
<p align="center"><i>Tray menu (right-click the tray icon)</i></p>

## Safe by design

Plugged **only reads**. It never installs, updates or disables drivers, never changes power, USB or PCIe settings, never resets ports or devices, and never writes to a disk. Drive health is read with read-only queries. The one action it can take is **Safe eject**, through your operating system's own eject, the same as the system tray. Anything riskier opens Device Manager (or its macOS and Linux equivalents) so you do it there on purpose. Details: [SPECIFICATION.md §3](SPECIFICATION.md#3-safety-plugged-never-harms-the-computer).

## Fast and light

Event-driven, no polling, no web view, no background service. Measured on Windows (details in [docs/perf.md](docs/perf.md)): about 0 % CPU when idle, window open or minimised, and 75 to 120 MB of memory with the window open, most of it the graphics driver.

## Build this fork

The app and CLI work without an internet connection. This fork removes the updater, remote image loading and automatic Fleet sharing. Old settings cannot enable those features. Search online opens your default browser only on request. Review the displayed model and USB vendor/product codes before using it. The AI integration is optional and uses local standard input and output. External agents may send data to their own providers.

### What you need

1. **Rust** (stable, 1.95 or newer) from [rustup.rs](https://rustup.rs). `rust-toolchain.toml` picks the right version for you.
2. **A C compiler and `pkg-config`** (some dependencies have C parts).
3. **Linux only, for the window:** the development files for keyboard handling, X11/Wayland, fonts and sound, and a **Vulkan** driver to run it (Mesa's `radv` or `anv`, `lavapipe` for software rendering, or NVIDIA's own driver). The command alone (`--cli`) needs none of these, and no GPU.

| System | Packages |
|---|---|
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev libx11-xcb-dev libxcb1-dev libxcb-xkb-dev libfontconfig1-dev libfreetype-dev libasound2-dev libzstd-dev mesa-vulkan-drivers` |
| Fedora, RHEL, Rocky, Alma | `sudo dnf install gcc pkgconf-pkg-config libxkbcommon-devel libxkbcommon-x11-devel wayland-devel vulkan-loader-devel libxcb-devel fontconfig-devel freetype-devel alsa-lib-devel libzstd-devel mesa-vulkan-drivers` |
| Arch, Manjaro, EndeavourOS | `sudo pacman -S --needed base-devel pkgconf libxkbcommon libxkbcommon-x11 wayland vulkan-icd-loader libxcb fontconfig freetype2 alsa-lib zstd` (and your GPU's `vulkan-*` driver) |
| openSUSE | `sudo zypper install gcc pkg-config libxkbcommon-devel libxkbcommon-x11-devel wayland-devel vulkan-devel libxcb-devel fontconfig-devel freetype2-devel alsa-devel libzstd-devel` |
| Alpine, or any box without a desktop | `apk add build-base` (or your system's compiler), then `tools/install_from_source.sh --cli` |
| macOS 13+ | `xcode-select --install` |
| Windows 10/11 | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++" |

### By hand

Fetch the locked dependencies once on a connected development machine. For an air-gapped build, use a vendored source bundle with the required Rust toolchain and OS build tools already installed. Skip the fetch in that case.

```bash
cargo fetch --locked                            # connected setup only
cargo build --release --frozen -p plugged       # the app (on macOS and Linux also the command)
cargo build --release --frozen -p plugged-cli   # the command alone: no GUI, no GPU
./target/release/plugged                        # open the window
./target/release/plugged-cli summary            # or: list, ports, issues, report --json
```

On Windows the app is `target\release\plugged.exe` and the console command `target\release\plugged-cli.exe`. `python tools/package.py <version>` makes the same installers, zips, disk images and Linux packages as the releases, on the system it runs on.

### On a headless box or a server

The command reads the same data as the app and suits scripts, cron and monitoring:

```bash
plugged summary                 # devices, links at full speed, issues
plugged issues                  # exit code 1 when there are any
plugged report --json > report.json
sudo plugged list               # Linux: memory module details need root
plugged list bus:usb is:slow    # filters: plugged help filter
plugged device "Samsung T7" --json   # one device in full
plugged ports                   # ports and slots, and what's in them
plugged leftovers               # Windows: remembered devices, pairings and drivers
plugged help                    # every command; plugged help <command> for one
```

Every command takes `--json`, with stable fields (`plugged help json`).

### For AI agents (MCP)

`plugged mcp` is a read-only Model Context Protocol server, so an AI app can ask what's connected, what's slow and why. It's off until you turn it on in Plugged's Settings › AI agents. Then:

```bash
claude mcp add plugged -- plugged mcp
```

or in a client's config: `{ "mcpServers": { "plugged": { "command": "plugged", "args": ["mcp"] } } }`. Agents that use a shell can read `plugged agents` (also [docs/agents.md](docs/agents.md)) to learn the command, or load it as a skill: `plugged skill > ~/.claude/skills/plugged/SKILL.md` (also [docs/skill/SKILL.md](docs/skill/SKILL.md)). OS device IDs, which can hold serial numbers, stay out of agent output unless asked for with `--ids`.

## Privacy

### Local Fleet and private reports

In **All → Fleet**, click **Import JSON…** and select reports from local storage or a USB drive. Use Ctrl+K and search for Fleet if the window is narrow. Reports are ranked by problems, then warnings. Click a row for advice. Select a file again to refresh it. Clear list forgets imported summaries without deleting any files. Closing the application also clears the list.

Use **Export → JSON** on each computer and choose a descriptive filename. Default JSON reports use report-local device and port numbers. They omit the computer name, OS identifiers, raw properties and eject targets. Review display names before sharing. See [PRIVACY.md](PRIVACY.md).

For private diagnosis use **Export → Full JSON… → Save private file…** and choose a new local file. The CLI equivalent is `plugged report --json --full` on standard output. It contains the full scan, including hidden devices, computer name, raw properties, identifiers and possible serial numbers. Keep it out of synced folders, shared logs and support tickets. Fleet accepts both formats and original Plugged JSON reports. Select up to 64 reports, each at most 16 MiB. The command line does not publish files to a shared folder.

**Search online** in device details or Ctrl+Shift+G sends the displayed search text to your browser. Choose Google, DuckDuckGo, Bing or DeviceHunt in the dropdown. This feature needs internet in the browser. Fleet imports never open links.

## For contributors

- [SPECIFICATION.md](SPECIFICATION.md): what Plugged does and where the data comes from on each system.
- [DESIGN.md](DESIGN.md): colours, type, density, icons and components.
- [AGENTS.md](AGENTS.md): rules for people and coding agents, starting with "never harm the computer".
- Mockups: `docs/mockups/`. Regenerate the screenshots and icon PNGs with `bash tools/screenshots.sh` (needs Chrome or Edge).

## Licence

Plugged is free software under the [GNU Affero General Public License v3.0 or later](LICENSE). Third-party notices are in [NOTICE](NOTICE). See also the [Terms of Use](TERMS.md) and the [Privacy Policy](PRIVACY.md).

Inspired by [WhatCable](https://www.whatcable.uk/) for macOS and by Windows Device Manager. Not affiliated with either.
