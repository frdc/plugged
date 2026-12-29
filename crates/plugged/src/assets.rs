// SPDX-License-Identifier: AGPL-3.0-or-later

//! Icons embedded in the binary, so nothing is read from disk at start-up
//! (DESIGN.md § Icons).

use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

#[path = "icons_list.rs"]
mod list;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(list::ICONS
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, b)| Cow::Borrowed(*b)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(list::ICONS
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| SharedString::from(*p))
            .collect())
    }
}

/// An embedded icon's SVG by name: `svg_bytes("refresh")`.
pub fn svg_bytes(name: &str) -> Option<&'static [u8]> {
    let path = format!("icons/{name}.svg");
    list::ICONS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, b)| *b)
}

/// An icon's asset path by name: `icon("ssd")`.
pub fn icon(name: &str) -> SharedString {
    SharedString::from(format!("icons/{name}.svg"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_images_render_with_the_offline_graphics_stack() {
        for &(name, data) in list::ICONS {
            if name.ends_with(".png") {
                assert!(image::load_from_memory(data).is_ok(), "{name}");
                continue;
            }
            let tree =
                resvg::usvg::Tree::from_data(data, &resvg::usvg::Options::default()).unwrap();
            for size in [16, 24, 48] {
                let mut pixels = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
                let scale = size as f32 / tree.size().width();
                resvg::render(
                    &tree,
                    resvg::tiny_skia::Transform::from_scale(scale, scale),
                    &mut pixels.as_mut(),
                );
                assert!(pixels.pixels().iter().any(|p| p.alpha() != 0), "{name}");
            }
        }
    }
}
