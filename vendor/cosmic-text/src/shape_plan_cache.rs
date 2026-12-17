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

/// OpenType features turned on for monospace fonts, set once at startup (the VS Code
/// `editor.fontLigatures` setting). Plans are cached per font, so it must not change afterwards.
static MONOSPACE_FEATURES: std::sync::OnceLock<Vec<rustybuzz::Feature>> = std::sync::OnceLock::new();

/// Sets the OpenType feature tags (such as `ss01` or `calt`) applied to monospace fonts.
/// Only the first call has an effect.
pub fn set_monospace_features(tags: &[&str]) {
    let features = tags
        .iter()
        .filter_map(|tag| {
            let bytes: [u8; 4] = tag.as_bytes().try_into().ok()?;
            Some(rustybuzz::Feature::new(
                rustybuzz::ttf_parser::Tag::from_bytes(&bytes),
                1,
                ..,
            ))
        })
        .collect();
    let _ = MONOSPACE_FEATURES.set(features);
}

/// A helper structure for caching rustybuzz shape plans.
#[derive(Default)]
pub struct ShapePlanCache(HashMap<ShapePlanKey, rustybuzz::ShapePlan>);

impl ShapePlanCache {
    pub fn get(&mut self, font: &Font, buffer: &rustybuzz::UnicodeBuffer) -> &rustybuzz::ShapePlan {
        let key = ShapePlanKey {
            font_id: font.id(),
            direction: buffer.direction(),
            script: buffer.script(),
            language: buffer.language(),
        };
        match self.0.entry(key) {
            Entry::Occupied(occ) => occ.into_mut(),
            Entry::Vacant(vac) => {
                let ShapePlanKey {
                    direction,
                    script,
                    language,
                    ..
                } = vac.key();
                let features: &[rustybuzz::Feature] = if font.rustybuzz().is_monospaced() {
                    MONOSPACE_FEATURES.get().map_or(&[], |features| features.as_slice())
                } else {
                    &[]
                };
                let plan = rustybuzz::ShapePlan::new(
                    font.rustybuzz(),
                    *direction,
                    Some(*script),
                    language.as_ref(),
                    features,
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
