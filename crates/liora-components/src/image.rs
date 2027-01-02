//! Image module.
//!
//! This public module implements the Liora image component with local/remote loading, preview, and thumbnail helpers. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use crate::preview::Preview;
pub use crate::preview::render_image_preview;
use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, ObjectFit, Pixels, RenderImage, RenderOnce,
    SharedString, Style, ViewElement as Component, Window, div, prelude::*, px, relative,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control image fit behavior.
pub enum ImageFit {
    /// Scales the image to fill the frame, cropping when necessary.
    Fill,
    #[default]
    /// Scales the image to fit fully inside the frame.
    Contain,
    /// Places the watermark in the cover region.
    Cover,
    /// Only scales the image down when it exceeds the frame.
    ScaleDown,
    /// Disables the optional visual affordance.
    None,
}

impl ImageFit {
    /// Borrows this value as object fit.
    pub fn as_object_fit(self) -> ObjectFit {
        match self {
            ImageFit::Fill => ObjectFit::Fill,
            ImageFit::Contain => ObjectFit::Contain,
            ImageFit::Cover => ObjectFit::Cover,
            ImageFit::ScaleDown => ObjectFit::ScaleDown,
            ImageFit::None => ObjectFit::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Visual presets for the built-in loading indicator shown by [`Image`] and
/// [`Preview`] while an asynchronous image source is being fetched or decoded.
pub enum ImageLoadingStyle {
    #[default]
    /// Animated native [`crate::Spinner`] paired with a concise "Loading" label.
    Spinner,
    /// Compact centered [`crate::Spinner`] without text, suited for thumbnails
    /// and dense grids.
    Minimal,
    /// Full-bleed shimmering [`crate::Skeleton`] surface matching the frame radius.
    Skeleton,
    /// Soft frosted pulsing placeholder with a subtle image icon.
    Pulse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control image radius behavior.
pub enum ImageRadius {
    /// Disables the optional visual affordance.
    None,
    /// Uses compact sizing metrics.
    Small,
    #[default]
    /// Uses medium/default sizing metrics.
    Medium,
    /// Uses expanded sizing metrics.
    Large,
    /// Uses the `Round` option for `ImageRadius`.
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Fluent native GPUI component for rendering Liora image ring.
pub struct ImageRing {
    /// Width used by layout or hit-testing calculations.
    pub width: Pixels,
    /// Color token or explicit color applied to the visual element.
    pub color: Hsla,
}

impl ImageRing {
    /// Creates `ImageRing` initialized from the supplied width, and color.
    pub fn new(width: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        Self {
            width: width.into(),
            color: color.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Configuration options for image round options rendering and interaction behavior.
pub struct ImageRoundOptions {
    /// Whether the image is clipped to a square frame.
    pub crop_to_square: bool,
    /// Optional decorative ring drawn around the image.
    pub ring: Option<ImageRing>,
}

impl Default for ImageRoundOptions {
    fn default() -> Self {
        Self::circle()
    }
}

impl ImageRoundOptions {
    /// Uses circular shape or clipping.
    pub fn circle() -> Self {
        Self {
            crop_to_square: true,
            ring: None,
        }
    }

    /// Sets the without square crop value used by the component.
    pub fn without_square_crop() -> Self {
        Self {
            crop_to_square: false,
            ring: None,
        }
    }

    /// Sets the ring value used by the component.
    pub fn ring(mut self, ring: ImageRing) -> Self {
        self.ring = Some(ring);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// Options that control image source behavior.
pub enum ImageSource {
    /// Loads image content from a URL-style asset path.
    Url(SharedString),
    /// Loads image content from a local filesystem path.
    File(PathBuf),
}

impl ImageSource {
    /// Creates this value from input.
    pub fn from_input(input: impl Into<SharedString>) -> Self {
        let input = input.into();
        if let Some(path) = parse_file_protocol(input.as_ref()) {
            ImageSource::File(path)
        } else {
            ImageSource::Url(input)
        }
    }

    /// Returns whether file is currently true for this value.
    pub fn is_file(&self) -> bool {
        matches!(self, ImageSource::File(_))
    }

    /// Returns whether url is currently true for this value.
    pub fn is_url(&self) -> bool {
        matches!(self, ImageSource::Url(_))
    }
}

/// Fluent native GPUI component for rendering Liora image.
pub struct Image {
    src: Option<ImageSource>,
    embedded: Option<&'static [u8]>,
    alt: Option<SharedString>,
    width: Option<Pixels>,
    height: Option<Pixels>,
    fit: ImageFit,
    radius: ImageRadius,
    bordered: bool,
    shadow: bool,
    grayscale: bool,
    preview: bool,
    show_loading: bool,
    loading_style: ImageLoadingStyle,
    round_options: ImageRoundOptions,
    placeholder: Option<Arc<dyn Fn() -> AnyElement + 'static>>,
    fallback: Option<Arc<dyn Fn() -> AnyElement + 'static>>,
}

impl Image {
    /// Creates `Image` initialized from the supplied src.
    pub fn new(src: impl Into<SharedString>) -> Self {
        Self {
            src: Some(ImageSource::from_input(src)),
            embedded: None,
            alt: None,
            width: None,
            height: None,
            fit: ImageFit::Contain,
            radius: ImageRadius::Medium,
            bordered: true,
            shadow: false,
            grayscale: false,
            preview: false,
            show_loading: true,
            loading_style: ImageLoadingStyle::default(),
            round_options: ImageRoundOptions::default(),
            placeholder: None,
            fallback: None,
        }
    }

    /// Creates an image from bytes embedded in the application binary.
    pub fn embedded(bytes: &'static [u8]) -> Self {
        let mut image = Self::empty();
        image.embedded = Some(bytes);
        image
    }

    /// Creates or applies an empty-state visual treatment.
    pub fn empty() -> Self {
        Self {
            embedded: None,
            src: None,
            alt: None,
            width: None,
            height: None,
            fit: ImageFit::Contain,
            radius: ImageRadius::Medium,
            bordered: true,
            shadow: false,
            grayscale: false,
            preview: false,
            show_loading: true,
            loading_style: ImageLoadingStyle::default(),
            round_options: ImageRoundOptions::default(),
            placeholder: None,
            fallback: None,
        }
    }

    /// Sets the image or preview source.
    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(ImageSource::from_input(src));
        self.embedded = None;
        self
    }

    /// Enables or disables the built-in loading indicator while an asynchronous
    /// image source is fetching or decoding.
    ///
    /// Defaults to `true`. Custom placeholders supplied via
    /// [`Image::placeholder`] still render when provided.
    pub fn loading(mut self, enabled: bool) -> Self {
        self.show_loading = enabled;
        self
    }

    /// Selects the visual preset used for the built-in loading indicator when
    /// [`Image::loading`] is enabled.
    ///
    /// Also propagates to the click-to-preview overlay when [`Image::preview`]
    /// is enabled.
    pub fn loading_style(mut self, style: ImageLoadingStyle) -> Self {
        self.loading_style = style;
        self
    }

    /// Returns whether the built-in loading indicator is currently enabled.
    ///
    /// Defaults to `true`.
    pub fn is_loading_enabled(&self) -> bool {
        self.show_loading
    }

    /// Returns the currently configured [`ImageLoadingStyle`].
    ///
    /// Defaults to [`ImageLoadingStyle::Spinner`].
    pub fn current_loading_style(&self) -> ImageLoadingStyle {
        self.loading_style
    }

    /// Sets the local filesystem path.
    pub fn file(mut self, path: impl Into<PathBuf>) -> Self {
        self.src = Some(ImageSource::File(path.into()));
        self.embedded = None;
        self
    }

    /// Creates a component source from a local file path.
    pub fn local(path: impl Into<PathBuf>) -> Self {
        Self::empty().file(path)
    }

    /// Sets alternate text used when an image source is unavailable.
    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    /// Sets the component width token used during GPUI layout.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Sets an explicit icon size while preserving the default color behavior.
    pub fn size(mut self, width: impl Into<Pixels>, height: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self.height = Some(height.into());
        self
    }

    /// Sets the thumbnail value used by the component.
    pub fn thumbnail(self) -> Self {
        self.size(px(180.0), px(120.0))
    }

    /// Applies the predefined thumbnail sm sizing preset.
    pub fn thumbnail_sm(self) -> Self {
        self.size(px(132.0), px(88.0))
    }

    /// Uses square shape or clipping.
    pub fn square(mut self, size: impl Into<Pixels>) -> Self {
        let size = size.into();
        self.width = Some(size);
        self.height = Some(size);
        self
    }

    /// Applies the predefined square lg sizing preset.
    pub fn square_lg(self) -> Self {
        self.square(px(96.0))
    }

    /// Sets the fit value used by the component.
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    /// Sets the fill value used by the component.
    pub fn fill(mut self) -> Self {
        self.fit = ImageFit::Fill;
        self
    }

    /// Sets the contain value used by the component.
    pub fn contain(mut self) -> Self {
        self.fit = ImageFit::Contain;
        self
    }

    /// Sets the cover value used by the component.
    pub fn cover(mut self) -> Self {
        self.fit = ImageFit::Cover;
        self
    }

    /// Sets the scale down value used by the component.
    pub fn scale_down(mut self) -> Self {
        self.fit = ImageFit::ScaleDown;
        self
    }

    /// Sets the corner radius used by the rendered frame.
    pub fn radius(mut self, radius: ImageRadius) -> Self {
        self.radius = radius;
        self
    }

    /// Disables radius rendering or behavior.
    pub fn no_radius(mut self) -> Self {
        self.radius = ImageRadius::None;
        self
    }

    /// Toggles round behavior.
    pub fn round(mut self) -> Self {
        self.radius = ImageRadius::Round;
        self.round_options = ImageRoundOptions::default();
        self
    }

    /// Sets the round options value used by the component.
    pub fn round_options(mut self, options: ImageRoundOptions) -> Self {
        self.radius = ImageRadius::Round;
        self.round_options = options;
        self
    }

    /// Sets the round ring value used by the component.
    pub fn round_ring(mut self, ring: ImageRing) -> Self {
        self.radius = ImageRadius::Round;
        self.round_options = self.round_options.ring(ring);
        self
    }

    /// Sets the round sleeve value used by the component.
    pub fn round_sleeve(self) -> Self {
        self.round_ring(ImageRing::new(px(6.0), gpui::white().opacity(0.72)))
    }

    /// Sets the bordered value used by the component.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Disables border rendering or behavior.
    pub fn no_border(mut self) -> Self {
        self.bordered = false;
        self
    }

    /// Sets the shadow value used by the component.
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// Sets the grayscale value used by the component.
    pub fn grayscale(mut self, grayscale: bool) -> Self {
        self.grayscale = grayscale;
        self
    }

    /// Sets the preview value used by the component.
    pub fn preview(mut self, preview: bool) -> Self {
        self.preview = preview;
        self
    }

    /// Renders the supplied element while a remote image is loading.
    pub fn placeholder<E>(mut self, placeholder: impl Fn() -> E + 'static) -> Self
    where
        E: IntoElement,
    {
        self.placeholder = Some(Arc::new(move || placeholder().into_any_element()));
        self
    }

    /// Renders the supplied element when loading fails or no source is set.
    pub fn fallback<E>(mut self, fallback: impl Fn() -> E + 'static) -> Self
    where
        E: IntoElement,
    {
        self.fallback = Some(Arc::new(move || fallback().into_any_element()));
        self
    }

    /// Performs the fit kind operation used by this component.
    pub fn fit_kind(&self) -> ImageFit {
        self.fit
    }

    /// Performs the radius kind operation used by this component.
    pub fn radius_kind(&self) -> ImageRadius {
        self.radius
    }

    /// Performs the round config operation used by this component.
    pub fn round_config(&self) -> ImageRoundOptions {
        self.round_options
    }

    /// Performs the dimensions operation used by this component.
    pub fn dimensions(&self) -> (Option<Pixels>, Option<Pixels>) {
        (self.width, self.height)
    }

    /// Returns the configured image source, if one is available.
    pub fn source(&self) -> Option<&ImageSource> {
        self.src.as_ref()
    }
    /// Returns whether preview enabled is currently enabled or available.
    pub fn preview_enabled(&self) -> bool {
        self.preview
    }
}

impl RenderOnce for Image {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let radius = match self.radius {
            ImageRadius::None => px(0.0),
            ImageRadius::Small => px(theme.radius.sm),
            ImageRadius::Medium => px(theme.radius.md),
            ImageRadius::Large => px(theme.radius.lg),
            ImageRadius::Round => px(999.0),
        };
        let alt = self.alt.clone().unwrap_or_else(|| "Image".into());

        let mut frame = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(radius)
            .bg(theme.neutral.hover);

        if let Some(width) = self.width {
            frame = frame.w(width);
        }
        if let Some(height) = self.height {
            frame = frame.h(height);
        }
        if self.width.is_none() && self.height.is_none() {
            frame = frame.w(px(160.0)).h(px(100.0));
        }
        if self.bordered {
            frame = frame.border_1().border_color(theme.neutral.border);
        }
        if self.shadow {
            frame = frame.shadow_md();
        }

        let raster_image = if let Some(bytes) = self.embedded {
            load_embedded_render_image(bytes)
                .map(ImageState::Ready)
                .unwrap_or(ImageState::Failed)
        } else {
            match &self.src {
                Some(source) => load_image_state(source, window, cx),
                None => ImageState::Failed,
            }
        };
        let preview_image = match &raster_image {
            ImageState::Ready(image) => Some(image.clone()),
            _ => None,
        };
        let has_source = self.src.is_some() || self.embedded.is_some();
        if has_source {
            let show_loading = self.show_loading;
            let loading_style = self.loading_style;
            let custom_placeholder = self.placeholder;
            let fallback = self.fallback.unwrap_or_else({
                let theme = theme.clone();
                || Arc::new(move || default_fallback(&theme, alt.clone()))
            });
            match raster_image {
                ImageState::Ready(image) => {
                    frame = frame.child(div().absolute().top_0().left_0().size_full().child(
                        RasterImageElement {
                            image,
                            fit: self.fit.as_object_fit(),
                            grayscale: self.grayscale,
                            radius,
                            round: self.radius == ImageRadius::Round,
                            round_options: self.round_options,
                        },
                    ));
                }
                ImageState::Loading => {
                    if let Some(placeholder) = custom_placeholder {
                        frame = frame.child(placeholder());
                    } else if show_loading {
                        frame =
                            frame.child(render_image_loading(&theme, loading_style, radius, false));
                    }
                }
                ImageState::Failed => frame = frame.child(fallback()),
            }
        } else {
            frame = frame.child(
                self.fallback
                    .map(|fallback| fallback())
                    .unwrap_or_else(|| default_empty(&theme)),
            );
        }

        if let Some(ring) = self.round_options.ring
            && self.radius == ImageRadius::Round
        {
            frame = frame.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(RingSleeveElement { ring }),
            );
        }

        if self.preview {
            frame = frame
                .cursor_pointer()
                .hover(|s| s.border_color(theme.primary.base).shadow_lg());
            let has_preview_image = preview_image.is_some();
            let mut preview = Preview::from_render_image(preview_image)
                .loading(self.show_loading)
                .loading_style(self.loading_style)
                .hover_effect(false);
            if !has_preview_image && let Some(source) = self.src {
                preview = preview.with_source(source);
            }
            return preview.child(frame).into_any_element();
        }

        frame.into_any_element()
    }
}

impl IntoElement for Image {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

fn parse_file_protocol(input: &str) -> Option<PathBuf> {
    let path = input.strip_prefix("file://")?;
    if path.is_empty() {
        return None;
    }
    Some(expand_tilde_path(path))
}

fn expand_tilde_path(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = std::env::var_os("HOME")
    {
        return PathBuf::from(home).join(rest);
    }
    PathBuf::from(path)
}

pub(crate) struct RasterImageElement {
    pub(crate) image: Arc<RenderImage>,
    pub(crate) fit: ObjectFit,
    pub(crate) grayscale: bool,
    pub(crate) radius: Pixels,
    pub(crate) round: bool,
    pub(crate) round_options: ImageRoundOptions,
}

impl Element for RasterImageElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        if self.image.frame_count() == 0 {
            return;
        }
        // Let GPUI sample the original atlas tile. The clip and fit rectangles
        // differ for Cover, so a CPU square crop would duplicate the full raster.
        let (clip, fit) = if self.round && self.round_options.crop_to_square {
            let side = bounds.size.width.min(bounds.size.height);
            let square = Bounds::centered_at(bounds.center(), gpui::size(side, side));
            (square, &ObjectFit::Cover)
        } else {
            (bounds, &self.fit)
        };
        let image_bounds = fit.get_bounds(clip, self.image.size(0));
        let visible = clip.intersect(&image_bounds);
        let radii = Corners::all(self.radius).clamp_radii_for_quad_size(visible.size);
        let _ = window.paint_image(
            visible,
            image_bounds,
            radii,
            self.image.clone(),
            0,
            self.grayscale,
        );
    }
}

struct RingSleeveElement {
    ring: ImageRing,
}

impl Element for RingSleeveElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let side = bounds.size.width.min(bounds.size.height);
        let sleeve_bounds = Bounds {
            origin: gpui::point(
                bounds.origin.x + (bounds.size.width - side) / 2.0,
                bounds.origin.y + (bounds.size.height - side) / 2.0,
            ),
            size: gpui::size(side, side),
        };
        window.paint_quad(gpui::PaintQuad {
            bounds: sleeve_bounds,
            corner_radii: Corners::all(side / 2.0),
            background: gpui::transparent_black().into(),
            border_widths: gpui::Edges::all(self.ring.width),
            border_color: self.ring.color,
            border_style: gpui::BorderStyle::Solid,
        });
    }
}

pub(crate) enum ImageState {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

// GPUI coalesces concurrent requests by source, runs the future on its background
// executor, and notifies only the views waiting for the result. Keep our decoder
// so hosts without GPUI's optional codec still support the same image formats.
struct RasterAsset;

impl gpui::Asset for RasterAsset {
    type Source = ImageSource;
    type Output = Option<Arc<RenderImage>>;

    fn load(
        source: ImageSource,
        _: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        async move {
            match source {
                ImageSource::File(path) => render_image_from_bytes(&std::fs::read(path).ok()?),
                #[cfg(feature = "remote-images")]
                ImageSource::Url(url) => fetch_remote_render_image(&url),
                #[cfg(not(feature = "remote-images"))]
                ImageSource::Url(_) => None,
            }
        }
    }
}

#[derive(Default)]
struct MountedImages(HashMap<ImageSource, usize>);

impl gpui::Global for MountedImages {}

pub(crate) fn load_image_state(
    source: &ImageSource,
    window: &mut Window,
    cx: &mut App,
) -> ImageState {
    #[cfg(not(feature = "remote-images"))]
    if source.is_url() {
        return ImageState::Failed;
    }
    // Check the bounded L1 remote memory cache synchronously so remounted
    // thumbnails and Preview overlays render on the very first frame (0 ms).
    #[cfg(feature = "remote-images")]
    if let ImageSource::Url(url) = source {
        if let Some(hit) = remote_memory_cache_get(url.as_ref()) {
            return ImageState::Ready(hit);
        }
    }
    // A thumbnail and a preview can share a source across windows. Unmounting
    // the last consumer releases completed pixels and cancels pending work.
    window.use_keyed_state(("liora-raster", gpui::hash(source)), cx, |_, cx| {
        *cx.default_global::<MountedImages>()
            .0
            .entry(source.clone())
            .or_default() += 1;
        cx.on_release(|source, cx| {
            let Some(owners) = cx.global_mut::<MountedImages>().0.get_mut(source) else {
                return;
            };
            *owners -= 1;
            if *owners == 0 {
                cx.global_mut::<MountedImages>().0.remove(source);
                cx.remove_asset::<RasterAsset>(source);
            }
        })
        .detach();
        source.clone()
    });
    match window.use_asset::<RasterAsset>(source, cx) {
        None => ImageState::Loading,
        Some(Some(image)) => ImageState::Ready(image),
        Some(None) => ImageState::Failed,
    }
}

pub(crate) fn load_render_image(
    source: &ImageSource,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    match load_image_state(source, window, cx) {
        ImageState::Ready(image) => Some(image),
        _ => None,
    }
}

#[cfg(feature = "remote-images")]
const MAX_REMOTE_IMAGE_BYTES: u64 = 32 * 1024 * 1024;

#[cfg(feature = "remote-images")]
#[derive(Default)]
struct RemoteMemoryCache {
    images: HashMap<String, Arc<RenderImage>>,
    order: std::collections::VecDeque<String>,
    bytes: usize,
}

#[cfg(feature = "remote-images")]
impl RemoteMemoryCache {
    fn get(&mut self, url: &str) -> Option<Arc<RenderImage>> {
        let hit = self.images.get(url)?.clone();
        // Refresh LRU recency so hot thumbnails stay warm across tab switches.
        if let Some(pos) = self.order.iter().position(|k| k == url) {
            if let Some(key) = self.order.remove(pos) {
                self.order.push_back(key);
            }
        }
        Some(hit)
    }

    fn insert(&mut self, url: String, image: Arc<RenderImage>) {
        const MAX_BYTES: usize = 64 * 1024 * 1024;
        const MAX_ENTRIES: usize = 128;
        let pixel_bytes = image.as_bytes(0).map_or(0, <[u8]>::len);
        if pixel_bytes > MAX_BYTES {
            return;
        }
        if let Some(existing) = self.images.remove(&url) {
            self.bytes = self
                .bytes
                .saturating_sub(existing.as_bytes(0).map_or(0, <[u8]>::len));
            self.order.retain(|k| k != &url);
        }
        while self.order.len() >= MAX_ENTRIES || self.bytes + pixel_bytes > MAX_BYTES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(old) = self.images.remove(&oldest) {
                self.bytes = self
                    .bytes
                    .saturating_sub(old.as_bytes(0).map_or(0, <[u8]>::len));
            }
        }
        self.order.push_back(url.clone());
        self.bytes += pixel_bytes;
        self.images.insert(url, image);
    }
}

#[cfg(feature = "remote-images")]
static REMOTE_MEMORY_CACHE: std::sync::LazyLock<Mutex<RemoteMemoryCache>> =
    std::sync::LazyLock::new(|| Mutex::new(RemoteMemoryCache::default()));

#[cfg(feature = "remote-images")]
fn remote_memory_cache_get(url: &str) -> Option<Arc<RenderImage>> {
    if is_loopback_url(url) {
        return None;
    }
    REMOTE_MEMORY_CACHE.lock().ok()?.get(url)
}

#[cfg(feature = "remote-images")]
fn remote_memory_cache_insert(url: &str, image: &Arc<RenderImage>) {
    if is_loopback_url(url) {
        return;
    }
    if let Ok(mut cache) = REMOTE_MEMORY_CACHE.lock() {
        cache.insert(url.to_owned(), image.clone());
    }
}

#[cfg(feature = "remote-images")]
fn is_loopback_url(url: &str) -> bool {
    let Some(rest) = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
    else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1" || host == "::1"
}

#[cfg(feature = "remote-images")]
fn remote_disk_cache_path(url: &str) -> Option<PathBuf> {
    if is_loopback_url(url) {
        return None;
    }
    // Deterministic 64-bit FNV-1a hash keeps cache filenames short and portable.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in url.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let dir = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("liora")
        .join("remote-images");
    Some(dir.join(format!("{hash:016x}.img")))
}

#[cfg(feature = "remote-images")]
fn shared_http_agent(loopback: bool) -> &'static ureq::Agent {
    use std::time::Duration;
    static REMOTE_AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
        // Reuse a shared connection pool (TCP + TLS keep-alive) across all
        // remote image fetches and honor standard environment proxy settings.
        let mut builder = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(15)))
            .max_redirects(4);
        if let Some(proxy) = ureq::Proxy::try_from_env() {
            builder = builder.proxy(Some(proxy));
        }
        builder.build().new_agent()
    });
    static LOOPBACK_AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
        // Bypass system proxies for loopback servers so local tests and dev hosts connect directly.
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(15)))
            .max_redirects(4)
            .proxy(None)
            .build()
            .new_agent()
    });
    if loopback {
        &LOOPBACK_AGENT
    } else {
        &REMOTE_AGENT
    }
}

#[cfg(feature = "remote-images")]
fn fetch_remote_render_image(url: &str) -> Option<Arc<RenderImage>> {
    use std::io::Read;

    // L1: decoded in-memory LRU cache.
    if let Some(hit) = remote_memory_cache_get(url) {
        return Some(hit);
    }

    // L2: persistent disk byte cache (avoids network round-trips across restarts).
    let disk_path = remote_disk_cache_path(url);
    if let Some(path) = &disk_path {
        if let Ok(cached_bytes) = std::fs::read(path) {
            if let Some(image) = render_image_from_bytes(&cached_bytes) {
                remote_memory_cache_insert(url, &image);
                return Some(image);
            }
        }
    }

    let agent = shared_http_agent(is_loopback_url(url));
    let response = agent.get(url).call().ok()?;
    let hinted_len = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0)
        .min(16 * 1024 * 1024);
    let mut bytes = Vec::with_capacity(hinted_len);
    response
        .into_body()
        .into_reader()
        .take(MAX_REMOTE_IMAGE_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_REMOTE_IMAGE_BYTES {
        return None;
    }

    let image = render_image_from_bytes(&bytes)?;
    remote_memory_cache_insert(url, &image);

    // Best-effort atomic write to L2 disk cache.
    if let Some(path) = disk_path {
        if let Some(parent) = path.parent() {
            if std::fs::create_dir_all(parent).is_ok() {
                let tmp = path.with_extension("tmp");
                if std::fs::write(&tmp, &bytes).is_ok() {
                    let _ = std::fs::rename(&tmp, &path);
                }
            }
        }
    }
    Some(image)
}

// Embedded bytes have static identities and must remain usable by Preview's
// synchronous constructor. Bound both decoded pixels and zero-byte failures.
type EmbeddedKey = (usize, usize);

#[derive(Default)]
struct EmbeddedCache {
    images: HashMap<EmbeddedKey, Option<Arc<RenderImage>>>,
    order: std::collections::VecDeque<EmbeddedKey>,
    bytes: usize,
}

impl EmbeddedCache {
    fn insert(&mut self, key: EmbeddedKey, image: Option<Arc<RenderImage>>) {
        const MAX_BYTES: usize = 64 * 1024 * 1024;
        const MAX_ENTRIES: usize = 128;
        let length = |image: &Option<Arc<RenderImage>>| {
            image
                .as_ref()
                .and_then(|image| image.as_bytes(0))
                .map_or(0, <[u8]>::len)
        };
        let bytes = length(&image);
        if bytes > MAX_BYTES {
            return;
        }
        while self.order.len() >= MAX_ENTRIES || self.bytes + bytes > MAX_BYTES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(old) = self.images.remove(&oldest) {
                self.bytes -= length(&old);
            }
        }
        self.order.push_back(key);
        self.bytes += bytes;
        self.images.insert(key, image);
    }
}

pub(crate) fn load_embedded_render_image(bytes: &'static [u8]) -> Option<Arc<RenderImage>> {
    static CACHE: std::sync::LazyLock<Mutex<EmbeddedCache>> =
        std::sync::LazyLock::new(|| Mutex::new(EmbeddedCache::default()));
    let key = (bytes.as_ptr() as usize, bytes.len());
    if let Some(hit) = CACHE.lock().ok()?.images.get(&key) {
        return hit.clone();
    }
    // Avoid serializing unrelated decodes or holding a lock across the codec.
    let image = render_image_from_bytes(bytes);
    let mut cache = CACHE.lock().ok()?;
    if let Some(hit) = cache.images.get(&key) {
        return hit.clone();
    }
    cache.insert(key, image.clone());
    image
}

fn render_image_from_bytes(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let format = image::guess_format(bytes).ok()?;
    let data = image::load_from_memory_with_format(bytes, format)
        .ok()?
        .into_rgba8();
    render_rgba(data).ok()
}

// Only decoded RGBA input needs the red/blue swap. GPUI owns the validated frame.
pub(crate) fn render_rgba(mut buffer: image::RgbaImage) -> gpui::Result<Arc<RenderImage>> {
    for pixel in buffer.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    render_bgra(buffer)
}

// The image crate supplies the storage type, but these bytes are already BGRA.
// Predecoded frames work even when a host omits GPUI's optional image decoder.
pub(crate) fn render_bgra(buffer: image::RgbaImage) -> gpui::Result<Arc<RenderImage>> {
    let (width, height) = buffer.dimensions();
    let frame =
        gpui::ImageFrame::from_bgra(width, height, buffer.into_raw(), std::time::Duration::ZERO)?;
    Ok(Arc::new(RenderImage::from_frames([frame])))
}

pub(crate) fn render_image_loading(
    theme: &liora_theme::Theme,
    style: ImageLoadingStyle,
    radius: Pixels,
    dark_backdrop: bool,
) -> AnyElement {
    let text_color = if dark_backdrop {
        gpui::white().opacity(0.86)
    } else {
        theme.neutral.text_3
    };
    let icon_color = if dark_backdrop {
        gpui::white().opacity(0.76)
    } else {
        theme.neutral.icon
    };
    let spinner_color = if dark_backdrop {
        gpui::white().opacity(0.92)
    } else {
        theme.primary.base
    };

    let skeleton_bg = if dark_backdrop {
        gpui::white().opacity(0.14)
    } else {
        theme.neutral.border.opacity(0.45)
    };
    let pulse_bg = if dark_backdrop {
        gpui::white().opacity(0.10)
    } else {
        theme.primary.base.opacity(0.08)
    };

    match style {
        ImageLoadingStyle::Spinner => div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .size_full()
            .text_color(text_color)
            .child(crate::Spinner::new().size(px(20.0)).color(spinner_color))
            .child(div().text_xs().child("Loading"))
            .into_any_element(),
        ImageLoadingStyle::Minimal => div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .child(crate::Spinner::new().size(px(18.0)).color(spinner_color))
            .into_any_element(),
        ImageLoadingStyle::Skeleton => crate::Skeleton::new()
            .shimmer(true)
            .template(move |_, _| {
                div()
                    .size_full()
                    .rounded(radius)
                    .bg(skeleton_bg)
                    .into_any_element()
            })
            .into_any_element(),
        ImageLoadingStyle::Pulse => crate::Skeleton::new()
            .shimmer(false)
            .template(move |_, _| {
                div()
                    .size_full()
                    .rounded(radius)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1p5()
                    .bg(pulse_bg)
                    .child(Icon::new(IconName::Image).size(px(22.0)).color(icon_color))
                    .child(div().text_xs().text_color(text_color).child("Loading"))
                    .into_any_element()
            })
            .into_any_element(),
    }
}

fn default_fallback(theme: &liora_theme::Theme, alt: SharedString) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .size_full()
        .text_color(theme.neutral.text_3)
        .child(
            Icon::new(IconName::ImageOff)
                .size(px(24.0))
                .color(theme.neutral.icon),
        )
        .child(div().text_xs().child(alt))
        .into_any_element()
}

fn default_empty(theme: &liora_theme::Theme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .size_full()
        .text_color(theme.neutral.text_3)
        .child(
            Icon::new(IconName::Image)
                .size(px(24.0))
                .color(theme.neutral.icon),
        )
        .child(div().text_xs().child("No image"))
        .into_any_element()
}

#[cfg(all(test, feature = "remote-images"))]
#[path = "image/http_tests.rs"]
mod http_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn still_frames_validate_dimensions_and_convert_channels_once() {
        // Distinct channels and partial alpha expose double swaps and premultiplication.
        let pixels = image::RgbaImage::from_raw(1, 1, vec![11, 22, 33, 44]).unwrap();
        let converted = render_rgba(pixels.clone()).unwrap();
        assert_eq!(converted.as_bytes(0).unwrap(), &[33, 22, 11, 44]);
        assert_eq!(converted.frame_duration(0), std::time::Duration::ZERO);
        assert_eq!(
            render_bgra(pixels).unwrap().as_bytes(0).unwrap(),
            &[11, 22, 33, 44]
        );
        assert!(render_bgra(image::RgbaImage::new(0, 1)).is_err());
        assert!(render_rgba(image::RgbaImage::new(1, 0)).is_err());
    }

    #[test]
    fn image_thumbnail_sets_preview_dimensions() {
        let image = Image::new("https://example.com/image.png").thumbnail();

        assert_eq!(image.width, Some(px(180.0)));
        assert_eq!(image.height, Some(px(120.0)));
    }

    #[test]
    fn image_demo_size_helpers_track_common_examples() {
        let thumbnail_sm = Image::new("https://example.com/image.png").thumbnail_sm();
        assert_eq!(thumbnail_sm.width, Some(px(132.0)));
        assert_eq!(thumbnail_sm.height, Some(px(88.0)));

        let square_lg = Image::new("https://example.com/image.png").square_lg();
        assert_eq!(square_lg.width, Some(px(96.0)));
        assert_eq!(square_lg.height, Some(px(96.0)));
    }

    #[test]
    fn image_round_sleeve_sets_ring_configuration() {
        let image = Image::new("https://example.com/image.png").round_sleeve();

        assert_eq!(image.radius, ImageRadius::Round);
        assert_eq!(
            image.round_options.ring.map(|ring| ring.width),
            Some(px(6.0))
        );
    }

    #[cfg(not(feature = "remote-images"))]
    #[test]
    fn offline_url_uses_the_fallback_immediately() {
        use gpui::{Context, Render, TestAppContext};
        use std::{cell::Cell, rc::Rc};

        // Test the public rendering path so a disabled fetch cannot leave a loading tile.
        struct OfflineImage(Rc<Cell<bool>>);
        impl Render for OfflineImage {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let failed = self.0.clone();
                Image::new("https://example.invalid/photo.png")
                    .placeholder(|| -> gpui::Div {
                        panic!("offline builds must not schedule a fetch")
                    })
                    .fallback(move || {
                        failed.set(true);
                        div()
                    })
            }
        }
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let failed = Rc::new(Cell::new(false));
        let window = app.add_window(|_, _| OfflineImage(failed.clone()));
        app.update_window(window.into(), |_, window, cx| window.draw(cx))
            .unwrap();
        assert!(failed.get());
        window
            .update(&mut app, |_, window, _| window.remove_window())
            .unwrap();
    }

    #[cfg(feature = "remote-images")]
    #[test]
    fn remote_image_renders_placeholder_only_while_loading() {
        use gpui::{Context, Render, TestAppContext};
        use std::{cell::Cell, rc::Rc};

        struct ImageProbe {
            url: SharedString,
            loading: Rc<Cell<usize>>,
            failed: Rc<Cell<usize>>,
        }

        impl Render for ImageProbe {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let loading = self.loading.clone();
                let failed = self.failed.clone();
                Image::new(self.url.clone())
                    .placeholder(move || {
                        let loading = loading.clone();
                        div()
                            .child("Pending image")
                            .on_children_prepainted(move |_, _, _| {
                                loading.set(loading.get() + 1);
                            })
                    })
                    .fallback(move || {
                        let failed = failed.clone();
                        div()
                            .child("Unavailable image")
                            .on_children_prepainted(move |_, _, _| {
                                failed.set(failed.get() + 1);
                            })
                    })
            }
        }

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        // Use the existing loopback fixture to cover success without writing
        // synthetic states into a cache owned by the runtime.
        let (url, server) =
            super::http_tests::serve(200, super::http_tests::QOI.to_vec(), 0).unwrap();
        let loading = Rc::new(Cell::new(0));
        let failed = Rc::new(Cell::new(0));
        let window = app.add_window(|_, _| ImageProbe {
            url: url.clone().into(),
            loading: loading.clone(),
            failed: failed.clone(),
        });
        app.update_window(window.into(), |_, window, cx| window.draw(cx))
            .unwrap();
        assert!(loading.get() > 0);
        app.run_until_parked();
        server.join().unwrap().unwrap();
        loading.set(0);
        app.update_window(window.into(), |_, window, cx| window.draw(cx))
            .unwrap();
        assert_eq!((loading.get(), failed.get()), (0, 0));
        window
            .update(&mut app, |_, window, _| window.remove_window())
            .unwrap();
        app.run_until_parked();
        assert!(!app.read(|cx| cx.has_asset::<RasterAsset>(&ImageSource::Url(url.into()))));

        let endpoint = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/missing.png", endpoint.local_addr().unwrap());
        drop(endpoint);
        let loading = Rc::new(Cell::new(0));
        let failed = Rc::new(Cell::new(0));
        let window = app.add_window(|_, _| ImageProbe {
            url: url.clone().into(),
            loading: loading.clone(),
            failed: failed.clone(),
        });
        app.update_window(window.into(), |_, window, cx| window.draw(cx))
            .unwrap();
        assert!(loading.get() > 0);
        app.run_until_parked();
        loading.set(0);
        app.update_window(window.into(), |_, window, cx| window.draw(cx))
            .unwrap();
        window
            .update(&mut app, |_, window, _| window.remove_window())
            .unwrap();
        app.run_until_parked();
        assert!(!app.read(|cx| cx.has_asset::<RasterAsset>(&ImageSource::Url(url.into()))));
        assert_eq!(loading.get(), 0);
        assert!(failed.get() > 0);
    }

    #[test]
    fn local_loads_share_pixels_until_the_last_window_unmounts() {
        const QOI: &[u8] = b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";
        let path =
            std::env::temp_dir().join(format!("liora-image-cache-{}.qoi", std::process::id()));
        std::fs::write(&path, QOI).unwrap();
        let source = ImageSource::File(path.clone());
        struct Page(PathBuf);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .child(Preview::local(self.0.clone()).child(div()))
                    .child(
                        Image::local(self.0.clone())
                            .round()
                            .placeholder(|| div().debug_selector(|| "loading".into()).size_full())
                            .fallback(|| div().debug_selector(|| "failed".into()).size_full()),
                    )
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let mut views: Vec<_> = (0..2)
            .map(|_| {
                let handle = app.add_window(|_, _| Page(path.clone()));
                gpui::VisualTestContext::from_window(handle.into(), &app)
            })
            .collect();
        views[0].update(|window, cx| window.draw(cx));
        assert!(views[0].debug_bounds("loading").is_some());
        app.run_until_parked();
        // Deleting the file exposes accidental second reads in the other view.
        std::fs::remove_file(&path).unwrap();
        let image = app.update(|cx| cx.fetch_asset::<RasterAsset>(&source).unwrap().unwrap());
        for view in &mut views {
            view.update(|window, cx| {
                window.draw(cx);
                assert!(window.has_image_atlas_entry(&image));
            });
            assert!(view.debug_bounds("loading").is_none());
            assert!(view.debug_bounds("failed").is_none());
        }
        let weak = Arc::downgrade(&image);
        drop(image);
        for (index, view) in views.iter_mut().enumerate() {
            view.update(|window, _| window.remove_window());
            app.run_until_parked();
            app.update(|cx| assert_eq!(cx.has_asset::<RasterAsset>(&source), index == 0));
            assert_eq!(weak.upgrade().is_some(), index == 0);
        }
        // Reopening a removed file must report failure rather than stale pixels.
        let handle = app.add_window(|_, _| Page(path));
        let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
        view.update(|window, cx| window.draw(cx));
        app.run_until_parked();
        view.update(|window, cx| window.draw(cx));
        assert!(view.debug_bounds("failed").is_some());
        app.quit();
    }

    #[test]
    fn embedded_cache_bounds_both_pixels_and_failed_decodes() {
        let mut cache = EmbeddedCache::default();
        let image = render_bgra(image::RgbaImage::new(512, 512)).unwrap();
        // Charge each source for the full frame without allocating 65 MiB in the test.
        for index in 0..65 {
            cache.insert((index, 0), Some(image.clone()));
        }
        assert_eq!(cache.bytes, 64 * 1024 * 1024);
        assert_eq!(cache.images.len(), 64);
        assert!(!cache.images.contains_key(&(0, 0)));
        for index in 0..129 {
            cache.insert((index, 1), None);
        }
        assert_eq!(cache.images.len(), 128);
        assert_eq!(cache.bytes, 0);
        assert_eq!(Arc::strong_count(&image), 1);
    }

    #[test]
    fn embedded_image_reuses_raster_without_extending_public_source_enum() {
        const BYTES: &[u8] =
            b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";

        fn exhaustive_source_match(source: &ImageSource) {
            match source {
                ImageSource::Url(_) => {}
                ImageSource::File(_) => {}
            }
        }

        let image = Image::embedded(BYTES).fit(ImageFit::Fill).preview(true);
        assert!(image.source().is_none());
        assert_eq!(image.fit_kind(), ImageFit::Fill);
        exhaustive_source_match(&ImageSource::from_input("https://example.com/image.png"));

        let decoded = load_embedded_render_image(BYTES).expect("valid embedded QOI image");
        assert_eq!(decoded.as_bytes(0).unwrap(), &[3, 2, 1, 255]);
        assert!(Arc::ptr_eq(
            &decoded,
            &load_embedded_render_image(BYTES).expect("cached embedded image")
        ));
        assert!(load_embedded_render_image(b"invalid image").is_none());
    }

    #[cfg(feature = "remote-images")]
    #[test]
    fn remote_cache_and_loopback_detection_work_correctly() {
        assert!(is_loopback_url("http://127.0.0.1:8080/a.png"));
        assert!(is_loopback_url("http://localhost:3000/a.png"));
        assert!(is_loopback_url("http://[::1]:9000/a.png"));
        assert!(!is_loopback_url("https://images.unsplash.com/photo.jpg"));
        assert!(remote_disk_cache_path("http://127.0.0.1:8080/a.png").is_none());
        assert!(remote_disk_cache_path("https://example.com/a.png").is_some());

        let decoded = render_image_from_bytes(super::http_tests::QOI).expect("valid QOI");
        let mut cache = RemoteMemoryCache::default();
        cache.insert("https://example.com/hero.png".into(), decoded.clone());
        let hit = cache
            .get("https://example.com/hero.png")
            .expect("L1 cache hit");
        assert!(Arc::ptr_eq(&decoded, &hit));
    }

    #[test]
    fn image_loading_toggle_and_styles_configure_and_render_cleanly() {
        let default_img = Image::new("https://example.invalid/a.png");
        assert!(default_img.is_loading_enabled());
        assert_eq!(
            default_img.current_loading_style(),
            ImageLoadingStyle::Spinner
        );

        let muted = Image::new("https://example.invalid/a.png")
            .loading(false)
            .loading_style(ImageLoadingStyle::Skeleton);
        assert!(!muted.is_loading_enabled());
        assert_eq!(muted.current_loading_style(), ImageLoadingStyle::Skeleton);

        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            for style in [
                ImageLoadingStyle::Spinner,
                ImageLoadingStyle::Minimal,
                ImageLoadingStyle::Skeleton,
                ImageLoadingStyle::Pulse,
            ] {
                let _ = render_image_loading(&theme, style, px(8.0), false);
                let _ = render_image_loading(&theme, style, px(8.0), true);
            }
        }
    }
}
