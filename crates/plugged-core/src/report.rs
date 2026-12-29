// SPDX-License-Identifier: AGPL-3.0-or-later

//! Local report export. Never serialize a full probe model for sharing.

use crate::issues::Issue;
use crate::model::Snapshot;

fn speed(s: Option<crate::Speed>) -> String {
    s.map(|s| s.short()).unwrap_or_else(|| "—".into())
}

pub fn markdown(snap: &Snapshot, issues: &[Issue]) -> String {
    let mut out = String::from("# Plugged report\n\n");
    if !issues.is_empty() {
        out.push_str("## Issues\n\n");
        for i in issues {
            out.push_str(&format!("- **{}**: {}\n", i.kind.label(), i.title));
        }
        out.push('\n');
    }
    out.push_str(
        "## Devices\n\n| Device | Kind | Bus | Running at | Capable of |\n|---|---|---|---|---|\n",
    );
    for d in snap.visible() {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            d.name.replace('|', "/"),
            d.kind.group(),
            d.bus_label,
            speed(d.running),
            speed(d.capable)
        ));
    }
    out
}

fn generated_at() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Explicit private export only. Keep separate from the filtered allowlist.
/// Include the full snapshot, including hidden devices and diagnostic notes.
pub fn full_json(snap: &Snapshot, issues: &[Issue], host: &str) -> String {
    #[derive(serde::Serialize)]
    struct Full<'a> {
        plugged: &'static str,
        generated_at: u64,
        host: &'a str,
        #[serde(flatten)]
        snapshot: &'a Snapshot,
        issues: &'a [Issue],
    }
    serde_json::to_string_pretty(&Full {
        plugged: env!("CARGO_PKG_VERSION"),
        generated_at: generated_at(),
        host,
        snapshot: snap,
        issues,
    })
    .unwrap_or_default()
}

pub fn json(snap: &Snapshot, issues: &[Issue]) -> String {
    use serde_json::json;
    // OS identifiers can contain serials, including in port and issue references.
    // Keep the relationships within this report without exporting the original keys.
    let device_id = |i: usize| format!("d-{}", i + 1);
    let port_id = |i: usize| format!("p-{}", i + 1);
    let devices: Vec<_> = snap
        .visible()
        .enumerate()
        .map(|(i, d)| {
            let port = d
                .port
                .as_ref()
                .and_then(|key| snap.ports.iter().position(|p| &p.id == key))
                .map(port_id);
            json!({
                "id": device_id(i), "name": d.name, "kind": d.kind, "bus": d.bus,
                "bus_label": d.bus_label, "port": port, "running": d.running,
                "capable": d.capable, "limit": d.limit, "vendor_id": d.vendor_id,
                "product_id": d.product_id, "manufacturer": d.manufacturer,
                "problem": d.problem, "has_driver": d.has_driver, "connected": d.connected,
                "link": d.link.as_ref().map(|l| json!({
                    "up": l.up, "wireless": l.wireless, "mbps": l.mbps, "full_duplex": l.full_duplex
                })),
                "health": d.health.as_ref().map(|h| json!({
                    "status": h.status, "temperature_c": h.temperature_c, "wear_pct": h.wear_pct,
                    "power_on_hours": h.power_on_hours
                }))
            })
        })
        .collect();
    let ports: Vec<_> = snap
        .ports
        .iter()
        .enumerate()
        .map(|(i, p)| {
            json!({
                "id": port_id(i), "name": p.name, "kind": p.kind, "bus": p.bus,
                "capable": p.capable, "spec": p.spec, "user_visible": p.user_visible
            })
        })
        .collect();
    let issues: Vec<_> = issues.iter().map(|issue| json!({
        "device": snap.visible().position(|d| d.id == issue.device).map(device_id),
        "kind": issue.kind, "severity": issue.severity, "title": issue.title, "advice": issue.advice
    })).collect();
    let board = snap.board.as_ref().map(|b| {
        json!({
            "maker": b.maker, "model": b.model, "cpu": b.cpu, "chipset": b.chipset
        })
    });
    let v = json!({
        "plugged": env!("CARGO_PKG_VERSION"), "generated_at": generated_at(), "devices": devices, "ports": ports,
        "board": board, "issues": issues
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

pub fn csv(snap: &Snapshot) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("name,kind,bus,running,capable,vendor_id,product_id\n");
    for d in snap.visible() {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            q(&d.name),
            q(d.kind.group()),
            q(&d.bus_label),
            q(&speed(d.running)),
            q(&speed(d.capable)),
            d.vendor_id.map(|v| format!("{v:04x}")).unwrap_or_default(),
            d.product_id.map(|v| format!("{v:04x}")).unwrap_or_default(),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bus, Device, IssueKind, Kind, Port, PortKind, Severity};

    #[test]
    fn report_keeps_relationships_without_hardware_identifiers() {
        let mut d = Device::new("private-device", "Desk mouse", Kind::Storage, Bus::Usb);
        d.instance_ids.push("private-serial".into());
        d.raw.push(("Instance ID".into(), "private-raw".into()));
        d.extra.push(("Serial".into(), "private-extra".into()));
        d.eject = Some("private-eject".into());
        d.port = Some("private-hub".into());
        let mut snap = Snapshot::default();
        snap.ports.push(Port {
            id: "private-hub".into(),
            name: "USB 1".into(),
            kind: PortKind::UsbA,
            bus: Bus::Usb,
            capable: None,
            user_visible: true,
            on_usb2_hub: false,
            spec: "USB".into(),
        });
        let issue = Issue {
            device: d.id.clone(),
            kind: IssueKind::Driver,
            severity: Severity::Warn,
            title: "Missing driver".into(),
            advice: "Check".into(),
        };
        snap.devices.push(d);
        let text = json(&snap, std::slice::from_ref(&issue));
        assert!(!text.contains("private"));
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["devices"][0]["name"], "Desk mouse");
        assert_eq!(v["issues"][0]["device"], "d-1");
        assert_eq!(v["devices"][0]["port"], "p-1");
        assert_eq!(v["ports"][0]["id"], "p-1");
        snap.devices[0].hidden = true;
        let hidden = json(&snap, &[issue]);
        assert!(!hidden.contains("private") && !hidden.contains("Desk mouse"));
    }
}
