// SPDX-License-Identifier: AGPL-3.0-or-later

//! `plugged` in a terminal (SPECIFICATION.md F50), for people, scripts and
//! AI agents. `plugged help` documents every command; `plugged agents` is a
//! guide for agents; `plugged mcp` serves the same data over MCP.
//!
//! On Windows this is the console `bin\plugged.exe` (the windowed app can't
//! print). On macOS and Linux the app binary runs these commands itself when
//! its first argument is one (`is_command`).

mod data;
mod help;
mod mcp;

use plugged_core::{DropoutLog, issues, report};

fn speed(s: Option<plugged_core::Speed>) -> String {
    s.map(|s| s.short()).unwrap_or_else(|| "—".into())
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        format!("{s:<n$}")
    } else {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    }
}

/// The overview, as `plugged help` prints it.
pub const HELP: &str = help::OVERVIEW;

const COMMANDS: [&str; 12] = [
    "summary",
    "list",
    "device",
    "ports",
    "issues",
    "leftovers",
    "report",
    "agents",
    "skill",
    "mcp",
    "help",
    "version",
];

/// A first argument this crate handles (the app binary hands these over).
pub fn is_command(arg: &std::ffi::OsStr) -> bool {
    arg.to_str()
        .is_some_and(|a| COMMANDS.contains(&a) || matches!(a, "--help" | "-h" | "--version" | "-V"))
}

/// The options every command understands. Anything else that starts with
/// `--` is a mistake; a single `-` starts a negated filter key.
const FLAGS: [&str; 9] = [
    "--full",
    "--json",
    "--all",
    "--ids",
    "--md",
    "--csv",
    "--help",
    "-h",
    "--version",
];

fn print_json(v: &serde_json::Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

/// Run a command; returns the process exit code.
pub fn run(args: Vec<String>) -> u8 {
    let cmd = args.first().map(String::as_str);
    match cmd {
        Some("--version" | "-V" | "version") => {
            println!("plugged {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        Some("help" | "--help" | "-h") => {
            return match args.get(1) {
                None => {
                    print!("{}", help::OVERVIEW);
                    0
                }
                Some(t) => match help::page(t) {
                    Some(p) => {
                        print!("{p}");
                        0
                    }
                    None => {
                        eprintln!(
                            "No help on \"{t}\". Commands and topics: {}, filter, json, privacy.\n",
                            COMMANDS.join(", ")
                        );
                        2
                    }
                },
            };
        }
        _ => {}
    }
    let has = |f: &str| args.iter().skip(1).any(|a| a == f);
    // `plugged <command> --help` shows that command's page.
    if let Some(c) = cmd
        && (has("--help") || has("-h"))
        && let Some(p) = help::page(c)
    {
        print!("{p}");
        return 0;
    }
    if let Some(bad) = args
        .iter()
        .skip(1)
        .find(|a| a.starts_with("--") && !FLAGS.contains(&a.as_str()))
    {
        eprintln!(
            "Unknown option: {bad}. Options: --json, --all, --ids (and for report: --md, --csv).\nSee: plugged help {}",
            cmd.unwrap_or("")
        );
        return 2;
    }
    if has("--full")
        && (cmd != Some("report")
            || !has("--json")
            || args
                .iter()
                .skip(1)
                .any(|a| !matches!(a.as_str(), "--full" | "--json")))
    {
        eprintln!("Use report --json --full for private output with raw identifiers.");
        return 2;
    }
    // Positional arguments after the command.
    let words: Vec<&str> = args
        .iter()
        .skip(1)
        .map(String::as_str)
        .filter(|a| !FLAGS.contains(a))
        .collect();
    let json = has("--json");
    match cmd {
        Some("agents") => {
            print!("{}", help::AGENTS);
            return 0;
        }
        Some("skill") => {
            print!("{}", help::SKILL);
            return 0;
        }
        Some("mcp") => return mcp::serve(),
        Some("leftovers") => {
            let l = plugged_probe::leftovers();
            if json {
                print_json(&data::leftovers(&l, has("--ids")));
                return 0;
            }
            if !cfg!(windows) {
                println!(
                    "Nothing to list: only Windows keeps devices and drivers that aren't connected."
                );
                return 0;
            }
            println!("Devices that aren't connected: {}", l.ghosts.len());
            for g in &l.ghosts {
                println!(
                    "  {} {} {}{}",
                    cut(&format!("{:?}", g.care).to_lowercase(), 8),
                    cut(&g.name, 40),
                    cut(&g.class, 14),
                    g.last_seen
                        .as_deref()
                        .map(|d| format!(" last seen {d}"))
                        .unwrap_or_default()
                );
                if has("--ids") {
                    println!(
                        "           {}",
                        plugged_core::leftovers::remove_command(&g.instance_id)
                    );
                }
            }
            println!(
                "Bluetooth pairings that aren't connected: {}",
                l.paired.len()
            );
            for p in &l.paired {
                println!(
                    "  {} {} {}{}",
                    cut(&format!("{:?}", p.care).to_lowercase(), 8),
                    cut(&p.name, 40),
                    cut(p.kind.as_deref().unwrap_or("Bluetooth"), 14),
                    p.last_connected
                        .as_deref()
                        .map(|d| format!(" last connected {d}"))
                        .unwrap_or_default()
                );
            }
            println!("Driver packages: {}", l.packages.len());
            for p in &l.packages {
                println!(
                    "  {} {} {} {}",
                    cut(&format!("{:?}", p.care()).to_lowercase(), 8),
                    cut(&p.inf, 12),
                    cut(p.provider.as_deref().unwrap_or("Unknown maker"), 28),
                    p.usage()
                );
            }
            println!(
                "\nPlugged never removes anything. Remove commands for devices: plugged leftovers --ids\n(instance IDs can contain serial numbers). Bluetooth: Settings › Bluetooth & devices."
            );
            return 0;
        }
        _ => {}
    }
    let snap = plugged_probe::snapshot();
    let list = issues(&snap, &DropoutLog::default(), 0);
    match cmd {
        None | Some("summary") => {
            if json {
                print_json(&data::summary(&snap, &list));
                return 0;
            }
            let visible: Vec<_> = snap.connected().collect();
            let full = visible
                .iter()
                .filter(|d| d.running.is_some() && !d.is_slow())
                .count();
            let linked = visible.iter().filter(|d| d.running.is_some()).count();
            println!(
                "{} devices · {} of {} links at full speed · {} issues",
                visible.len(),
                full,
                linked,
                list.len()
            );
            for i in &list {
                println!("  {:<8} {}", i.kind.label(), i.title);
            }
            if cmd.is_none() {
                println!("\nMore: plugged list, plugged issues, plugged help");
            }
        }
        Some("list") => {
            let devices = data::filtered(&snap, &list, &words.join(" "), has("--all"));
            if json {
                print_json(&data::list(&devices, &snap));
                return 0;
            }
            println!(
                "{} {} {} {} {} ID",
                cut("DEVICE", 38),
                cut("KIND", 13),
                cut("BUS", 22),
                cut("RUNNING", 14),
                cut("CAPABLE", 14),
            );
            for d in &devices {
                let extra = [
                    d.is_slow().then(|| "SLOW".to_string()),
                    d.polling_hz.map(|h| format!("{h} Hz")),
                    d.battery.map(|b| format!("battery {b} %")),
                    (!d.has_driver).then(|| "NO DRIVER".to_string()),
                    (d.problem != 0).then(|| format!("problem {}", d.problem)),
                    d.hidden.then(|| "(hidden)".to_string()),
                    (!d.connected).then(|| "not connected".to_string()),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
                println!(
                    "{} {} {} {} {} {}{}",
                    cut(&d.name, 38),
                    cut(&format!("{:?}", d.kind), 13),
                    cut(&d.bus_label, 22),
                    cut(&speed(d.running), 14),
                    cut(&speed(d.capable), 14),
                    data::handle(d),
                    if extra.is_empty() {
                        String::new()
                    } else {
                        format!("  {extra}")
                    }
                );
            }
            if devices.is_empty() {
                println!("Nothing matches. Filter syntax: plugged help filter");
            }
            for n in &snap.notes {
                println!("note: {n}");
            }
        }
        Some("device") => {
            let key = words.join(" ");
            let d = match data::find(&snap, &key) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            };
            let v = data::device_full(d, &snap, &list, has("--ids"));
            if json {
                print_json(&v);
                return 0;
            }
            println!("{}  ({})", d.name, data::handle(d));
            let line = |k: &str, val: &serde_json::Value| {
                let text = match val {
                    serde_json::Value::Null => return,
                    serde_json::Value::String(s) if s.is_empty() => return,
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Array(a) if a.is_empty() => return,
                    other => other.to_string(),
                };
                println!("  {} {text}", cut(k, 14));
            };
            for k in [
                "kind",
                "bus_label",
                "port",
                "running",
                "capable",
                "standard",
                "slow",
                "limit",
                "lanes_from",
                "slot",
                "maker",
                "vendor_id",
                "product_id",
                "problem_code",
                "battery_pct",
                "polling_hz",
                "power_ma",
                "os_ids",
            ] {
                line(k, &v[k]);
            }
            if let Some(dr) = &d.driver {
                println!(
                    "  {} {} {} {}",
                    cut("driver", 14),
                    dr.service.as_deref().unwrap_or(""),
                    dr.version.as_deref().unwrap_or(""),
                    dr.provider.as_deref().unwrap_or("")
                );
            }
            for (k, val) in &d.extra {
                println!("  {} {val}", cut(&k.to_lowercase(), 14));
            }
            for n in plugged_core::notes(d) {
                println!("  note           {n}");
            }
            for i in list.iter().filter(|i| i.device == d.id) {
                println!(
                    "  {} {}\n                 {}",
                    cut(&format!("{:?}", i.severity).to_lowercase(), 14),
                    i.title,
                    i.advice
                );
            }
        }
        Some("ports") => {
            if json {
                print_json(&data::ports(&snap));
                return 0;
            }
            for p in &snap.ports {
                println!("{}  [{}]  {}", p.name, p.spec, speed(p.capable));
                for d in snap.on_port(&p.id) {
                    println!("    {} — {}  {}", d.name, speed(d.running), data::handle(d));
                }
            }
        }
        Some("issues") => {
            if json {
                print_json(&data::issues(&snap, &list));
            } else {
                for i in &list {
                    println!("{:<8} {}\n         {}", i.kind.label(), i.title, i.advice);
                }
            }
            if !list.is_empty() {
                return 1;
            }
        }
        Some("report") => {
            let out = if has("--full") {
                report::full_json(&snap, &list, &plugged_probe::host_name())
            } else if json {
                report::json(&snap, &list)
            } else if has("--csv") {
                report::csv(&snap)
            } else {
                report::markdown(&snap, &list)
            };
            print!("{out}");
        }
        Some(other) => {
            eprintln!("Unknown command: {other}.\n\n{}", help::OVERVIEW);
            return 2;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_help_page() {
        for c in COMMANDS {
            if c != "help" && c != "version" {
                assert!(help::page(c).is_some(), "{c}");
                assert!(help::OVERVIEW.contains(c), "{c}");
            }
        }
        for t in ["filter", "json", "privacy"] {
            assert!(help::page(t).is_some());
        }
    }

    #[test]
    fn usage_errors_exit_2() {
        assert_eq!(run(vec!["help".into(), "nonsense".into()]), 2);
        assert_eq!(run(vec!["list".into(), "--bogus".into()]), 2);
        assert_eq!(run(vec!["help".into(), "filter".into()]), 0);
        assert_eq!(run(vec!["device".into(), "--help".into()]), 0);
    }
}
