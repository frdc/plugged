// SPDX-License-Identifier: AGPL-3.0-or-later

//! F44. Session-only report comparison. No directory scans or automatic writes.
use super::*;
use plugged_core::Severity;
use plugged_core::fleet::{self, Host};
use std::path::PathBuf;

const MAX_REPORTS: usize = 64;

#[derive(Default)]
pub(super) struct Fleet {
    reports: Vec<(PathBuf, Host)>,
    open: Option<usize>,
    loading: bool,
    note: String,
}

fn read_selected(paths: Vec<PathBuf>) -> Vec<(PathBuf, Host)> {
    paths
        .into_iter()
        .take(MAX_REPORTS)
        .filter_map(|path| {
            let data = plugged_probe::reports::read(&path).ok()?;
            let name = path.file_stem()?.to_string_lossy();
            let host = fleet::parse(&data, &name)?;
            Some((path, host))
        })
        .collect()
}

impl Fleet {
    pub(super) fn len(&self) -> usize {
        self.reports.len()
    }

    fn merge(&mut self, reports: Vec<(PathBuf, Host)>, selected: usize) {
        let mut imported = 0;
        for (path, host) in reports {
            if let Some(entry) = self.reports.iter_mut().find(|e| e.0 == path) {
                entry.1 = host;
            } else if self.len() < MAX_REPORTS {
                self.reports.push((path, host));
            } else {
                continue;
            }
            imported += 1;
        }
        self.reports.sort_by(|a, b| fleet::order(&a.1, &b.1));
        self.open = None;
        self.loading = false;
        self.note = if imported == selected {
            format!("Imported {imported}. Select the same files again to refresh.")
        } else {
            format!(
                "Imported {imported}, skipped {}. Select valid local reports up to 16 MiB each (64 files total).",
                selected - imported
            )
        };
    }
}

impl Main {
    fn import_fleet(&mut self, cx: &mut Context<Self>) {
        if self.fleet.loading {
            return;
        }
        let pick = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Import reports".into()),
        });
        self.fleet.loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let selection = pick.await;
            let Ok(Ok(Some(paths))) = selection else {
                let _ = this.update(cx, |m, cx| {
                    m.fleet.loading = false;
                    if !matches!(selection, Ok(Ok(None))) {
                        m.fleet.note = "Could not open the file picker.".into();
                    }
                    cx.notify();
                });
                return;
            };
            let selected = paths.len();
            let reports = cx
                .background_executor()
                .spawn(async move { read_selected(paths) })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.fleet.merge(reports, selected);
                cx.notify();
            });
        })
        .detach();
    }

    /// "5 min ago", "3 h ago", "2 days ago".
    fn age(at: u64) -> String {
        if at == 0 {
            return "time unknown".into();
        }
        let s = unix_now().saturating_sub(at);
        match s {
            0..=59 => "just now".into(),
            60..=3599 => format!("{} min ago", s / 60),
            3600..=86_399 => format!("{} h ago", s / 3600),
            _ => format!("{} days ago", s / 86_400),
        }
    }

    pub(super) fn fleet_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let button = |id: &'static str, label: &'static str, primary: bool| {
            div()
                .id(id)
                .flex_none()
                .h(px(26.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .rounded(px(7.0))
                .cursor_pointer()
                .bg(if primary { t.accent } else { t.raised })
                .text_color(if primary { t.bg } else { t.text })
                .when(!primary, |e| e.shadow(t.elev()).hover(|e| e.bg(t.hover)))
                .when(primary, |e| e.hover(|e| e.opacity(0.9)))
                .child(label)
        };
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px(px(14.0))
            .py(px(10.0))
            .text_size(px(12.5));
        list = list.child(
            div().flex().items_center().gap(px(10.0)).p(px(8.0))
                .child(div().text_size(px(14.0)).font_weight(FontWeight::SEMIBOLD).child("Local Fleet"))
                .child(div().flex_1())
                .when(!self.fleet.reports.is_empty() && !self.fleet.loading, |el| el.child(
                    button("fleet-clear","Clear list",false).on_click(cx.listener(|this,_:&ClickEvent,_,cx|{
                        this.fleet = Fleet::default();
                        cx.notify();
                    }))
                ))
                .child(button("fleet-import",if self.fleet.loading {"Reading…"} else {"Import JSON…"},true)
                    .on_click(cx.listener(|this,_:&ClickEvent,_,cx|this.import_fleet(cx))))
        ).child(div().px(px(8.0)).pb(px(6.0)).text_color(t.muted)
          .child("Choose local Plugged reports to compare computers. Only summaries stay in memory until you clear the list or quit."));
        if !self.fleet.note.is_empty() {
            list = list.child(
                div()
                    .px(px(8.0))
                    .pb(px(6.0))
                    .text_color(t.muted)
                    .child(self.fleet.note.clone()),
            );
        }
        let hosts = &self.fleet.reports;
        if hosts.is_empty() {
            return list.child(div().p(px(8.0)).text_color(t.faint)
                .child("On each computer, use Export → JSON. Give each file a distinct name and bring the files here on a USB drive."))
                .into_any_element();
        }
        let query = self.find.trim().to_lowercase();
        let mut found = false;
        let w = self.list_w - 28.0 - 16.0;
        for (i, (path, h)) in hosts.iter().enumerate() {
            let file = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if !query.is_empty()
                && !h.host.to_lowercase().contains(&query)
                && !file.to_lowercase().contains(&query)
                && !h
                    .issues
                    .iter()
                    .any(|issue| issue.title.to_lowercase().contains(&query))
            {
                continue;
            }
            found = true;
            let bad = h.count(Severity::Bad);
            let warn = h.count(Severity::Warn);
            let stale = unix_now().saturating_sub(h.generated_at) > 2 * 86_400;
            let open = self.fleet.open == Some(i);
            let (dot, status) = if bad > 0 {
                (
                    t.bad,
                    format!("{bad} problem{}", if bad == 1 { "" } else { "s" }),
                )
            } else if warn > 0 {
                (
                    t.warn,
                    format!("{warn} warning{}", if warn == 1 { "" } else { "s" }),
                )
            } else {
                (t.ok, "OK".to_string())
            };
            list = list.child(
                div()
                    .id(("host", i))
                    .h(px(34.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(t.line)
                    .cursor_pointer()
                    .when(open, |e| e.bg(t.sel_bg))
                    .when(!open, |e| e.hover(|e| e.bg(t.hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.fleet.open = if open { None } else { Some(i) };
                        cx.notify();
                    }))
                    .child(div().size(px(8.0)).flex_none().rounded_full().bg(dot))
                    .child(line_w(h.host.clone(), w * 0.22).font_weight(FontWeight::SEMIBOLD))
                    .child(line_w(status, w * 0.14).text_color(dot))
                    .child(
                        line_w(
                            h.issues
                                .first()
                                .map(|i| i.title.clone())
                                .unwrap_or_default(),
                            w * 0.38,
                        )
                        .text_color(t.muted),
                    )
                    .child(line_w(format!("{} devices", h.devices), w * 0.1).text_color(t.faint))
                    .child(
                        line_w(Self::age(h.generated_at), w * 0.14)
                            .text_color(if stale { t.warn } else { t.faint })
                            .text_size(px(11.5)),
                    ),
            );
            if open {
                list = list.child(
                    div()
                        .pl(px(26.0))
                        .py(px(4.0))
                        .text_color(t.faint)
                        .child(line_w(file, w - 32.0)),
                );
                for (j, issue) in h.issues.iter().enumerate() {
                    let fg = match issue.severity {
                        Severity::Bad => t.bad,
                        Severity::Warn => t.warn,
                        Severity::Info => t.muted,
                    };
                    list = list.child(
                        div()
                            .id(("host-issue", i * 1000 + j))
                            .pl(px(26.0))
                            .pr(px(8.0))
                            .py(px(5.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(ico(issue.kind.icon(), 13.0, fg))
                                    .child(line_w(issue.title.clone(), w - 40.0)),
                            )
                            .child(
                                div()
                                    .pl(px(21.0))
                                    .text_size(px(11.5))
                                    .text_color(t.faint)
                                    .child(issue.advice.clone()),
                            ),
                    );
                }
                if h.issues.is_empty() {
                    list = list.child(
                        div()
                            .pl(px(26.0))
                            .py(px(5.0))
                            .text_color(t.faint)
                            .child("No issues."),
                    );
                }
                if !h.plugged.is_empty() {
                    list = list.child(
                        div()
                            .pl(px(26.0))
                            .pb(px(6.0))
                            .text_size(px(11.0))
                            .text_color(t.faint)
                            .child(format!("Reported by Plugged {}", h.plugged)),
                    );
                }
            }
        }
        if !found {
            list = list.child(
                div()
                    .p(px(8.0))
                    .text_color(t.faint)
                    .child("No matching reports."),
            );
        }
        list.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_and_import_only_selected_files() {
        use plugged_core::{IssueKind, Kind, report};
        let tmp = std::env::temp_dir().canonicalize().unwrap();
        #[cfg(windows)]
        let tmp = PathBuf::from(tmp.to_string_lossy().trim_start_matches(r"\\?\"));
        let dir = tmp.join(format!("plugged-fleet-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let mut snap = Snapshot::default();
        let mut d = Device::new("internal", "Keyboard", Kind::Keyboard, Bus::Usb);
        d.hidden = true;
        d.raw.push(("Serial".into(), "private-test-value".into()));
        snap.devices.push(d);
        let bad = Issue {
            device: "internal".into(),
            kind: IssueKind::Problem,
            severity: Severity::Bad,
            title: "Check device".into(),
            advice: "Check connection".into(),
        };
        let save = |name: &str, content: &str| {
            let path = dir.join(name);
            plugged_probe::reports::save(&path, content, true).unwrap();
            path
        };
        let a = save("public.json", &report::json(&snap, &[]));
        let b = save(
            "private.json",
            &report::full_json(&snap, &[bad], "Private workstation"),
        );
        let c = save("ignored.json", &report::json(&snap, &[]));
        let invalid = save("bad.json", "not a report");
        let mut f = Fleet::default();
        f.merge(
            read_selected(vec![a.clone(), b.clone(), invalid.clone()]),
            3,
        );
        assert_eq!(f.len(), 2);
        assert_eq!(f.reports[0].1.count(Severity::Bad), 1);
        assert_eq!(f.reports[0].1.devices, 1);
        assert_eq!(f.reports[1].1.host, "public");
        assert_eq!(f.reports[1].1.devices, 0);
        assert!(!format!("{:?}", f.reports[0].1).contains("private-test-value"));
        drop(f);
        for path in [a, b, c, invalid] {
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn reimport_replaces_by_path_without_conflating_computers() {
        let mut f = Fleet::default();
        let host = || fleet::parse(br#"{"devices":[],"issues":[],"host":"pc"}"#, "x").unwrap();
        f.merge(
            vec![("a.json".into(), host()), ("b.json".into(), host())],
            3,
        );
        assert!(f.note.contains("skipped 1"));
        assert_eq!(f.len(), 2);
        f.open = Some(1);
        let mut h = host();
        h.devices = 5;
        f.merge(vec![("a.json".into(), h)], 1);
        assert_eq!(f.len(), 2);
        assert!(f.open.is_none());
        assert_eq!(f.reports[0].1.devices, 5);
    }
}
