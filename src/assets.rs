//! Explicit host-owned resource cache. Rendering never reads files.
use iced::widget::{image, svg};
use std::collections::BTreeMap;

#[derive(Default, Debug)]
pub struct Assets {
    entries: BTreeMap<String, Asset>,
}
#[derive(Debug)]
pub(crate) enum Asset {
    Image(image::Handle),
    Svg(svg::Handle),
    Error(String),
}
impl Assets {
    /// Decode once before rendering. Re-registering a key explicitly replaces its cache entry.
    pub fn image(&mut self, key: impl Into<String>, bytes: &[u8]) -> Result<(), String> {
        let key = key.into();
        let result: Result<_, String> = (|| {
            if bytes.len() > 16 * 1024 * 1024 {
                return Err("image exceeds 16 MiB encoded limit".into());
            }
            let mut reader = ::image::ImageReader::new(std::io::Cursor::new(bytes))
                .with_guessed_format()
                .map_err(|e| e.to_string())?;
            let mut limits = ::image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(64 * 1024 * 1024);
            reader.limits(limits);
            let decoded = reader.decode().map_err(|e| e.to_string())?;
            if u64::from(decoded.width()) * u64::from(decoded.height()) > 16 * 1024 * 1024 {
                return Err("image exceeds 64 MiB RGBA budget".into());
            }
            Ok(decoded)
        })();
        match result {
            Ok(decoded) => {
                let rgba = decoded.into_rgba8();
                self.entries.insert(
                    key,
                    Asset::Image(image::Handle::from_rgba(
                        rgba.width(),
                        rgba.height(),
                        rgba.into_raw(),
                    )),
                );
                Ok(())
            }
            Err(error) => {
                self.entries.insert(key, Asset::Error(error.clone()));
                Err(error)
            }
        }
    }
    /// Validate SVG before registering its stable handle. External resources are disabled.
    pub fn svg(&mut self, key: impl Into<String>, bytes: &[u8]) -> Result<(), String> {
        let key = key.into();
        if bytes.len() > 2 * 1024 * 1024 {
            let error = "SVG exceeds 2 MiB limit".to_owned();
            self.entries.insert(key, Asset::Error(error.clone()));
            return Err(error);
        }
        let options = usvg::Options {
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            ..Default::default()
        };
        match usvg::Tree::from_data(bytes, &options) {
            Ok(tree) => {
                self.entries.insert(
                    key,
                    Asset::Svg(svg::Handle::from_memory(
                        tree.to_string(&usvg::WriteOptions::default()).into_bytes(),
                    )),
                );
                Ok(())
            }
            Err(error) => {
                let error = error.to_string();
                self.entries.insert(key, Asset::Error(error.clone()));
                Err(error)
            }
        }
    }
    /// Inspect registration failures without touching the renderer or re-decoding.
    pub fn status(&self, key: &str) -> Result<&'static str, String> {
        match self.entries.get(key) {
            Some(Asset::Image(_)) => Ok("image"),
            Some(Asset::Svg(_)) => Ok("svg"),
            Some(Asset::Error(error)) => Err(error.clone()),
            None => Err(format!("unregistered asset {key:?}")),
        }
    }
    pub fn remove(&mut self, key: &str) {
        self.entries.remove(key);
    }
    pub(crate) fn get(&self, key: &str) -> Option<&Asset> {
        self.entries.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_lookups_reuse_stable_handles_and_errors_are_cached() {
        let mut assets = Assets::default();
        assets
            .image("image", include_bytes!("../ui/assets/gradient.png"))
            .unwrap();
        let Some(Asset::Image(handle)) = assets.get("image") else {
            panic!("missing image")
        };
        let first = handle.clone();
        for _ in 0..100 {
            let Some(Asset::Image(handle)) = assets.get("image") else {
                panic!("missing image")
            };
            assert_eq!(*handle, first);
        }
        assert!(assets.image("image", b"broken").is_err());
        assert!(assets.status("image").is_err());
        assets.remove("image");
        assert!(assets.get("image").is_none());
    }
}
