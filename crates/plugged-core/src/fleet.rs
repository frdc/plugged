// SPDX-License-Identifier: AGPL-3.0-or-later

//! Session-only summaries of explicitly selected reports. Never deserialize a
//! device as a live device or retain raw properties, IDs or eject targets.
use crate::{IssueKind, Severity};
use serde::{Deserialize, de::IgnoredAny};

#[derive(Debug, Deserialize)]
pub struct Finding {
    pub kind: IssueKind,
    pub severity: Severity,
    pub title: String,
    pub advice: String,
}

#[derive(Debug)]
pub struct Host {
    pub host: String,
    pub generated_at: u64,
    pub plugged: String,
    pub devices: usize,
    pub issues: Vec<Finding>,
}

impl Host {
    pub fn count(&self, severity: Severity) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == severity)
            .count()
    }
}

#[derive(Deserialize)]
struct Report {
    #[serde(default)]
    host: String,
    #[serde(default)]
    generated_at: u64,
    #[serde(default)]
    plugged: String,
    devices: Vec<IgnoredAny>,
    issues: Vec<Finding>,
}

fn label(s: &str, limit: usize) -> String {
    s.chars()
        .filter(|c| {
            !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Accept original Fleet exports and both offline formats. Reports without
/// a computer name use the selected filename, never the importing computer.
pub fn parse(data: &[u8], fallback: &str) -> Option<Host> {
    let data = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(data);
    let mut r: Report = serde_json::from_slice(data).ok()?;
    if r.issues.len() > 512 {
        return None;
    }
    for issue in &mut r.issues {
        issue.title = label(&issue.title, 256);
        issue.advice = label(&issue.advice, 1024);
        if issue.title.is_empty() {
            return None;
        }
    }
    r.issues.sort_by_key(|i| i.severity);
    let host = label(&r.host, 128);
    Some(Host {
        host: if host.is_empty() {
            label(fallback, 128)
        } else {
            host
        },
        generated_at: r.generated_at,
        plugged: label(&r.plugged, 48),
        devices: r.devices.len(),
        issues: r.issues,
    })
}

pub fn order(a: &Host, b: &Host) -> std::cmp::Ordering {
    b.count(Severity::Bad)
        .cmp(&a.count(Severity::Bad))
        .then_with(|| b.count(Severity::Warn).cmp(&a.count(Severity::Warn)))
        .then_with(|| a.host.to_lowercase().cmp(&b.host.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bus, Device, Issue, Kind, Snapshot, report};

    #[test]
    fn both_modes_and_legacy_reports_are_compatible() {
        let mut snap = Snapshot::default();
        let mut d = Device::new("private-id", "Mouse", Kind::Other, Bus::Usb);
        d.raw.push(("serial".into(), "private-raw".into()));
        d.battery = Some(60);
        snap.devices.push(d);
        let issue = Issue {
            device: "hidden".into(),
            kind: IssueKind::Driver,
            severity: Severity::Warn,
            title: "Driver".into(),
            advice: "Check".into(),
        };
        let issues = [issue];
        let safe = report::json(&snap, &issues);
        assert!(!safe.contains("private"));
        let full = report::full_json(&snap, &issues, "private-pc");
        let v: serde_json::Value = serde_json::from_str(&full).unwrap();
        assert_eq!(v["devices"][0]["battery"], 60);
        assert_eq!(v["devices"][0]["raw"][0][1], "private-raw");
        assert_eq!(v["issues"][0]["device"], "hidden");
        let a = parse(safe.as_bytes(), "local").unwrap();
        let b = parse(full.as_bytes(), "other").unwrap();
        assert_eq!(a.host, "local");
        assert_eq!(b.host, "private-pc");
        assert_eq!((a.devices, b.devices), (1, 1));
        assert_eq!(a.count(Severity::Warn), 1);
        assert_eq!(b.count(Severity::Warn), 1);
        assert!(a.generated_at > 0 && b.generated_at > 0);
        let c = parse(
            br#"{"devices":[],"issues":[],"host":"legacy","generated_at":42}"#,
            "x",
        )
        .unwrap();
        let mut hosts = [c, a];
        hosts.sort_by(order);
        assert_eq!(hosts[1].host, "legacy");
        assert_eq!(hosts[1].generated_at, 42);
    }

    #[test]
    fn invalid_issues_are_never_presented_as_healthy() {
        for bad in [
            "{}",
            "not JSON",
            r#"{"devices":[],"issues":[{}]}"#,
            r#"{"devices":[]}"#,
        ] {
            assert!(parse(bad.as_bytes(), "x").is_none());
        }
        let host = parse(b"\xef\xbb\xbf{\"devices\":[],\"issues\":[]}", "a\nb").unwrap();
        assert_eq!(host.host, "ab");
    }
}
