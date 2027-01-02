//! Bounded native formula and Mermaid diagram image cache with non-blocking
//! background rasterization so heavy diagrams never stall the GPUI UI thread.

use gpui::{App, RenderImage, SharedString};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    rc::Rc,
    sync::{Arc, LazyLock, Mutex},
};

/// Default per-cache capacity large enough for real multi-diagram documents
/// without thrashing on every scroll or cursor blink.
const DEFAULT_CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum AssetKind {
    Math(bool, [u8; 4]),
    Mermaid([u8; 3], [u8; 3]),
}

pub(super) type Rendered = Result<Arc<RenderImage>, SharedString>;

/// Non-blocking lookup status for asynchronous diagram/formula rasterization.
pub(super) enum AssetStatus {
    /// Rasterization is running on a background thread; UI should show a lightweight placeholder.
    Pending,
    /// Rasterization completed (cached in memory for instant 0 ms reuse).
    Ready(Rendered),
}

struct BoundedMap {
    capacity: usize,
    entries: HashMap<(AssetKind, SharedString), Rendered>,
    order: VecDeque<(AssetKind, SharedString)>,
}

impl BoundedMap {
    fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(&self, key: &(AssetKind, SharedString)) -> Option<Rendered> {
        self.entries.get(key).cloned()
    }

    fn insert(&mut self, key: (AssetKind, SharedString), value: Rendered) {
        if self.entries.contains_key(&key) {
            self.entries.insert(key, value);
            return;
        }
        while self.entries.len() >= self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.entries.remove(&oldest);
            } else {
                break;
            }
        }
        self.order.push_back(key.clone());
        self.entries.insert(key, value);
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

struct GlobalAsyncCache {
    map: BoundedMap,
    in_flight: HashSet<(AssetKind, SharedString)>,
}

static GLOBAL_ASSETS: LazyLock<Mutex<GlobalAsyncCache>> = LazyLock::new(|| {
    Mutex::new(GlobalAsyncCache {
        map: BoundedMap::new(DEFAULT_CAPACITY),
        in_flight: HashSet::new(),
    })
});

fn rasterize_asset(kind: AssetKind, source: &str) -> Rendered {
    match kind {
        AssetKind::Math(display, foreground) => {
            super::math::render_math(source, display, foreground, Default::default())
                .map(|output| {
                    debug_assert_eq!(output.png.len(), output.diagnostic.png_bytes);
                    output.image
                })
                .map_err(|error| SharedString::from(error.to_string()))
        }
        AssetKind::Mermaid(foreground, background) => {
            super::diagram::render_diagram(source, foreground, background)
                .map(|output| {
                    debug_assert_eq!(output.png.len(), output.diagnostic.png_bytes);
                    output.image
                })
                .map_err(|error| SharedString::from(error.to_string()))
        }
    }
}

#[derive(Clone)]
pub(super) struct AssetCache(Rc<RefCell<BoundedMap>>);

impl Default for AssetCache {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }
}

impl AssetCache {
    pub(super) fn with_capacity(capacity: usize) -> Self {
        Self(Rc::new(RefCell::new(BoundedMap::new(capacity))))
    }

    /// Synchronous cached render used by lightweight inline LaTeX formulas and
    /// deterministic unit tests.
    pub(super) fn render(&self, kind: AssetKind, source: &str) -> Rendered {
        let key = (kind, SharedString::from(source.to_owned()));
        if let Some(result) = self.0.borrow().get(&key) {
            return result;
        }
        if let Ok(global) = GLOBAL_ASSETS.lock()
            && let Some(hit) = global.map.get(&key)
        {
            self.0.borrow_mut().insert(key, hit.clone());
            return hit;
        }
        let result = rasterize_asset(kind, source);
        self.0.borrow_mut().insert(key.clone(), result.clone());
        if let Ok(mut global) = GLOBAL_ASSETS.lock() {
            global.map.insert(key, result.clone());
        }
        result
    }

    /// Non-blocking cache lookup that dispatches heavy rasterization (such as
    /// 2x HiDPI Mermaid SVG rendering) to GPUI's background executor so the UI
    /// thread never stalls.
    pub(super) fn get_or_spawn(&self, kind: AssetKind, source: &str, cx: &mut App) -> AssetStatus {
        let key = (kind, SharedString::from(source.to_owned()));
        if let Some(hit) = self.0.borrow().get(&key) {
            return AssetStatus::Ready(hit);
        }
        {
            let mut global = GLOBAL_ASSETS
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(hit) = global.map.get(&key) {
                self.0.borrow_mut().insert(key, hit.clone());
                return AssetStatus::Ready(hit);
            }
            if !global.in_flight.insert(key.clone()) {
                return AssetStatus::Pending;
            }
        }
        let source_owned = source.to_owned();
        let bg = cx.background_executor().clone();
        cx.spawn(async move |cx| {
            let rendered = bg
                .spawn(async move { rasterize_asset(kind, &source_owned) })
                .await;
            {
                let mut global = GLOBAL_ASSETS
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                global.in_flight.remove(&key);
                global.map.insert(key, rendered);
            }
            let _ = cx.update(|cx| {
                cx.refresh_windows();
            });
        })
        .detach();
        AssetStatus::Pending
    }
}

#[cfg(test)]
mod tests {
    use super::{Arc, AssetCache, AssetKind};

    #[test]
    fn diagram_cache_identity_includes_host_foreground_and_background() {
        let cache = AssetCache::default();
        let source = "flowchart LR\nA[Native] --> B[GPUI]\n";
        let light = AssetKind::Mermaid([20, 20, 20], [255, 255, 255]);
        let dark = AssetKind::Mermaid([240, 240, 240], [16, 16, 18]);
        let light_image = cache.render(light, source).unwrap();
        let dark_image = cache.render(dark, source).unwrap();
        assert!(!Arc::ptr_eq(&light_image, &dark_image));
        assert!(Arc::ptr_eq(
            &dark_image,
            &cache.render(dark, source).unwrap()
        ));
        let same_foreground = cache
            .render(AssetKind::Mermaid([240, 240, 240], [255, 255, 255]), source)
            .unwrap();
        assert!(!Arc::ptr_eq(&dark_image, &same_foreground));
    }

    #[test]
    fn math_cache_identity_includes_alpha() {
        let cache = AssetCache::default();
        let opaque = cache
            .render(AssetKind::Math(false, [24, 48, 72, 255]), "x")
            .unwrap();
        let translucent = cache
            .render(AssetKind::Math(false, [24, 48, 72, 128]), "x")
            .unwrap();
        assert!(!Arc::ptr_eq(&opaque, &translucent));
        assert!(Arc::ptr_eq(
            &translucent,
            &cache
                .render(AssetKind::Math(false, [24, 48, 72, 128]), "x")
                .unwrap()
        ));
    }

    #[test]
    fn caches_real_math_and_diagram_images_and_evicts_one_entry_at_capacity() {
        let cache = AssetCache::default();
        let math = cache
            .render(AssetKind::Math(true, [0, 0, 0, 255]), r"\frac{1}{2}")
            .unwrap();
        let same_math = cache
            .render(AssetKind::Math(true, [0, 0, 0, 255]), r"\frac{1}{2}")
            .unwrap();
        assert!(std::sync::Arc::ptr_eq(&math, &same_math));
        let dark_math = cache
            .render(AssetKind::Math(true, [255, 255, 255, 255]), r"\frac{1}{2}")
            .unwrap();
        assert!(!std::sync::Arc::ptr_eq(&math, &dark_math));
        assert!(std::sync::Arc::ptr_eq(
            &dark_math,
            &cache
                .render(AssetKind::Math(true, [255, 255, 255, 255]), r"\frac{1}{2}")
                .unwrap()
        ));

        let diagram = cache
            .render(
                AssetKind::Mermaid([0, 0, 0], [255, 255, 255]),
                "flowchart LR\nA[Start] --> B[Done]\n",
            )
            .unwrap();
        assert!(diagram.size(0).width.0 > 0);
        assert!(
            cache
                .render(
                    AssetKind::Mermaid([0, 0, 0], [255, 255, 255]),
                    "not a diagram"
                )
                .is_err()
        );

        let bounded = AssetCache::with_capacity(4);
        for source in ["bad 1", "bad 2", "bad 3", "bad 4", "bad 5"] {
            assert!(
                bounded
                    .render(AssetKind::Mermaid([0, 0, 0], [255, 255, 255]), source)
                    .is_err()
            );
        }
        assert_eq!(bounded.0.borrow().len(), 4);
    }
}
