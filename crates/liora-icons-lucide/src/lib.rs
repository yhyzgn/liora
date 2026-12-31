//! Bundled Lucide icon names for Liora's native GPUI icon component.
//!
//! The generated `IconName` enum maps each synchronized Lucide SVG asset to a
//! strongly typed Rust variant. Each variant can be passed directly to
//! `liora_icons::Icon::new(...)` or converted into a GPUI element.

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

use std::borrow::Cow;

impl IconName {
    /// Returns the same SVG asset path used by the native icon renderer.
    /// With `embed-common`, common icons carry their SVG payload in the path.
    pub fn svg_path(&self) -> String {
        liora_icons::IntoIconPath::icon_path(self).into_owned()
    }
}

impl liora_icons::IntoIconPath for IconName {
    fn icon_path(&self) -> Cow<'static, str> {
        // Inline payloads already resolve through IconAssetSource without disk access.
        #[cfg(feature = "embed-common")]
        if let Some(svg) = self.embedded_svg() {
            return liora_icons::inline_svg_asset_path(svg);
        }

        liora_icons::icon_svg_asset_path(
            self.set(),
            self.file(),
            Some(format!(
                "{}/assets/svgs/{}",
                env!("CARGO_MANIFEST_DIR"),
                self.file()
            )),
        )
    }
}

impl gpui::IntoElement for IconName {
    type Element = gpui::ViewElement<liora_icons::Icon>;
    fn into_element(self) -> Self::Element {
        liora_icons::Icon::new(self).into_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::AssetSource;
    use liora_icons::IntoIconPath;

    #[test]
    fn icon_paths_are_virtual_and_load_through_asset_source() {
        // An uncommon icon must retain its packaged and development lookup paths.
        let icon = IconName::Axis3d;
        let path = icon.icon_path();
        assert!(path.starts_with(liora_icons::ICON_SVG_ASSET_PREFIX));

        let bytes = liora_icons::IconAssetSource
            .load(&path)
            .expect("virtual icon loading should not error")
            .expect("virtual icon should resolve through IconAssetSource");
        let expected = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/svgs")
                .join(icon.file()),
        )
        .unwrap();
        assert_eq!(bytes.as_ref(), expected.as_slice());
    }
}
