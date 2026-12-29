// SPDX-License-Identifier: AGPL-3.0-or-later

//! Local information only. No external links or update service.
use super::*;

impl Main {
    pub(super) fn about_section(&self, t: &Theme, _cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .pt(px(4.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .size(px(48.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(12.0))
                            .bg(t.raised)
                            .shadow(t.elev())
                            .child(
                                svg()
                                    .path("brand/glyph.svg")
                                    .size(px(28.0))
                                    .text_color(t.accent),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(17.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Plugged"),
                            )
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_size(px(11.5))
                                    .text_color(t.faint)
                                    .child(format!("Version {} · Offline", env!("CARGO_PKG_VERSION"))),
                            ),
                    ),
            )
            .child(div().text_color(t.muted).child(
                "See what's plugged in, how it's connected, and whether it runs as fast as it can.",
            ))
            .child(div().text_color(t.muted).child("No updater or automatic sharing. Fleet imports local files only. Search online opens your browser on request."))
            .child(div().text_color(t.faint).child("frdc/plugged · AGPL-3.0-or-later"))
            .into_any_element()
    }
}
