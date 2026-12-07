use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

gpui_kit_assets::icon_assets!(ExtraIcons, [Languages, Trash]);

/// Brand mark, see `docs/brand.md`.
pub const MARK: &str = "brand/mark.svg";
const MARK_SVG: &[u8] = include_bytes!("../../../docs/brand/mark.svg");

/// Default component icons plus the brand mark and extra icons this app uses.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == MARK {
            return Ok(Some(Cow::Borrowed(MARK_SVG)));
        }
        match ExtraIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => gpui_kit_assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui_kit_assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        if MARK.starts_with(path) {
            paths.push(MARK.into());
        }
        Ok(paths)
    }
}
