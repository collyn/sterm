#[cfg(not(feature = "std"))]
use hashbrown::hash_map::Entry;
#[cfg(feature = "std")]
use std::collections::hash_map::Entry;

use crate::{Font, HashMap};

/// Key for caching shape plans.
#[derive(Debug, Hash, PartialEq, Eq)]
struct ShapePlanKey {
    font_id: fontdb::ID,
    direction: rustybuzz::Direction,
    script: rustybuzz::Script,
    language: Option<rustybuzz::Language>,
}

/// OpenType features applied to monospace fonts (the VS Code `editor.fontLigatures` setting).
/// The generation grows on every change so cached shape plans built with older features are dropped.
static MONOSPACE_FEATURES: std::sync::RwLock<Vec<rustybuzz::Feature>> =
    std::sync::RwLock::new(Vec::new());
static FEATURES_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn features_from<'a>(
    tags: &'a [&str],
    value: u32,
) -> impl Iterator<Item = rustybuzz::Feature> + 'a {
    tags.iter().filter_map(move |tag| {
        let bytes: [u8; 4] = tag.as_bytes().try_into().ok()?;
        Some(rustybuzz::Feature::new(
            rustybuzz::ttf_parser::Tag::from_bytes(&bytes),
            value,
            ..,
        ))
    })
}

/// Sets the OpenType feature tags applied to monospace fonts: those in `on` are switched on and
/// those in `off` switched off (so `calt` and `liga` can be disabled, as they are on by default).
/// Text laid out afterwards uses the new features.
pub fn set_monospace_features(on: &[&str], off: &[&str]) {
    let features: Vec<rustybuzz::Feature> = features_from(on, 1).chain(features_from(off, 0)).collect();
    let mut current = MONOSPACE_FEATURES.write().unwrap_or_else(|e| e.into_inner());
    let unchanged = current.len() == features.len()
        && current
            .iter()
            .zip(&features)
            .all(|(a, b)| a.tag == b.tag && a.value == b.value);
    if !unchanged {
        *current = features;
        FEATURES_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// A helper structure for caching rustybuzz shape plans.
#[derive(Default)]
pub struct ShapePlanCache {
    plans: HashMap<ShapePlanKey, rustybuzz::ShapePlan>,
    generation: u64,
}

impl ShapePlanCache {
    pub fn get(&mut self, font: &Font, buffer: &rustybuzz::UnicodeBuffer) -> &rustybuzz::ShapePlan {
        let generation = FEATURES_GENERATION.load(std::sync::atomic::Ordering::SeqCst);
        if generation != self.generation {
            self.plans.clear();
            self.generation = generation;
        }
        let key = ShapePlanKey {
            font_id: font.id(),
            direction: buffer.direction(),
            script: buffer.script(),
            language: buffer.language(),
        };
        match self.plans.entry(key) {
            Entry::Occupied(occ) => occ.into_mut(),
            Entry::Vacant(vac) => {
                let ShapePlanKey {
                    direction,
                    script,
                    language,
                    ..
                } = vac.key();
                let features: Vec<rustybuzz::Feature> = if font.rustybuzz().is_monospaced() {
                    MONOSPACE_FEATURES
                        .read()
                        .unwrap_or_else(|e| e.into_inner())
                        .clone()
                } else {
                    Vec::new()
                };
                let plan = rustybuzz::ShapePlan::new(
                    font.rustybuzz(),
                    *direction,
                    Some(*script),
                    language.as_ref(),
                    &features,
                );
                vac.insert(plan)
            }
        }
    }
}

impl core::fmt::Debug for ShapePlanCache {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ShapePlanCache").finish()
    }
}
