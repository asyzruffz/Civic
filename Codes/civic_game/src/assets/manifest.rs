//! Discover one project description by format, independent of its name.
use super::{AssetRoot, valid_asset_path};
use ron::from_str as parse_ron;
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error, MapAccess, Visitor},
};
use std::{
    collections::BTreeMap,
    fmt, fs,
    path::{Path, PathBuf},
};

pub struct AssetManifest {
    root: PathBuf,
    entries: BTreeMap<String, String>,
}

impl AssetRoot {
    pub fn manifest(&self) -> Result<AssetManifest, String> {
        AssetManifest::discover(self.path())?.ok_or_else(|| {
            format!(
                "Expected a .civic.ron manifest in {}",
                self.path().display()
            )
        })
    }
}

impl AssetManifest {
    /// Locate the nearest project containing an existing file or directory.
    pub fn containing(path: &Path) -> Result<Option<Self>, String> {
        for folder in path.ancestors().filter(|folder| folder.is_dir()) {
            if let Some(manifest) = Self::discover(folder)? {
                return Ok(Some(manifest));
            }
        }
        Ok(None)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn discover(root: &Path) -> Result<Option<Self>, String> {
        let mut source = None;
        let context = |e| format!("{}: {e}", root.display());
        for entry in fs::read_dir(root).map_err(context)? {
            let entry = entry.map_err(context)?;
            if !entry.file_name().to_string_lossy().ends_with(".civic.ron")
                || !entry.file_type().map_err(context)?.is_file()
            {
                continue;
            }
            if source.is_some() {
                return Err(format!(
                    "Multiple .civic.ron manifests in {}",
                    root.display()
                ));
            }
            source = Some(entry.path());
        }
        let Some(path) = source else { return Ok(None) };
        let Entries(entries) = read_ron(&path)?;
        for (key, path) in &entries {
            if key.trim().is_empty() || !valid_asset_path(path) {
                return Err(format!("Invalid asset entry {key:?} = {path:?}"));
            }
        }
        Ok(Some(Self {
            root: root.to_owned(),
            entries,
        }))
    }

    pub fn entries(&self) -> &BTreeMap<String, String> {
        &self.entries
    }

    pub fn relative(&self, key: &str) -> Result<&str, String> {
        self.entries
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("Missing manifest entry '{key}' in {}", self.root.display()))
    }

    pub fn path(&self, key: &str) -> Result<PathBuf, String> {
        Ok(self.root.join(self.relative(key)?))
    }

    pub fn read<T: DeserializeOwned>(&self, key: &str) -> Result<T, String> {
        read_ron(&self.path(key)?)
    }
}

pub(super) fn read_ron<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_ron(&text).map_err(|e| format!("{}: {e}", path.display()))
}

struct Entries(BTreeMap<String, String>);

impl<'de> Deserialize<'de> for Entries {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ManifestVisitor;

        impl<'de> Visitor<'de> for ManifestVisitor {
            type Value = Entries;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a map of unique asset roles to paths")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Entries, M::Error> {
                let mut entries = BTreeMap::new();
                while let Some((key, path)) = map.next_entry::<String, String>()? {
                    if entries.contains_key(&key) {
                        return Err(M::Error::custom(format!("Duplicate asset role '{key}'")));
                    }
                    entries.insert(key, path);
                }
                Ok(Entries(entries))
            }
        }

        deserializer.deserialize_map(ManifestVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::{Entries, parse_ron};

    #[test]
    fn duplicate_roles_are_an_error() {
        assert!(parse_ron::<Entries>(r#"{"title":"a","title":"b"}"#).is_err());
    }
}
