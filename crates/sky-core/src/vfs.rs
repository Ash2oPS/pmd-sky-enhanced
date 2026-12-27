//! A read-only, in-memory overlay experiment. Never resolve a virtual path on the host.
//! The caller classifies resources from a trusted inventory, not from a mod manifest.
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    Graphics = 1,
    Data = 2,
    Script = 3,
    Structure = 4,
    Executable = 5,
}

pub struct Asset<'a> {
    pub path: &'a str,
    pub payload: &'a [u8],
    pub kind: Kind,
}

pub struct Layer<'a> {
    pub id: &'a str,
    pub version: u32,
    /// Exact dependencies, also required to explicitly override a previous mod.
    pub requires: &'a [(&'a str, u32)],
    pub assets: &'a [Asset<'a>],
}

#[derive(Debug, PartialEq, Eq)]
pub enum MountError {
    BadPath,
    BadLayer,
    WrongDependency,
    Collision,
    UntrustedChange,
    TooLarge,
}

struct Entry<'a> {
    owner: &'a str,
    bytes: &'a [u8],
    kind: Kind,
}

pub struct Profile<'a> {
    files: BTreeMap<String, Entry<'a>>,
    key: [u8; 32],
}

// Keep names, dependencies, payloads and local fingerprints out of panic logs.
impl fmt::Debug for Asset<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Asset")
            .field("kind", &self.kind)
            .field("length", &self.payload.len())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Layer<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Layer")
            .field("assets", &self.assets.len())
            .field("dependencies", &self.requires.len())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Profile<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Profile")
            .field("files", &self.files.len())
            .finish_non_exhaustive()
    }
}

fn canonical(path: &str) -> Result<Cow<'_, str>, MountError> {
    if path.len() > 240
        || path.split('/').any(|part| {
            part.is_empty()
                || part.ends_with('.')
                || part.len() > 100
                || !part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
        })
    {
        return Err(MountError::BadPath);
    }
    if path.bytes().any(|b| b.is_ascii_uppercase()) {
        Ok(Cow::Owned(path.to_ascii_lowercase()))
    } else {
        Ok(Cow::Borrowed(path))
    }
}

/// Admission limits for the whole stack, including entries shadowed later.
/// These are separate counters, not a byte-accurate model of allocator RSS.
#[derive(Clone, Copy, Debug)]
pub struct MountBudget {
    pub payload_bytes: usize,
    pub path_bytes: usize,
    pub declarations: usize,
}

impl MountBudget {
    pub fn for_payload(payload_bytes: usize) -> Self {
        Self {
            payload_bytes,
            path_bytes: 16 << 20,
            declarations: 131_072,
        }
    }

    fn admit(mut self, layers: &[Layer<'_>]) -> Result<(), MountError> {
        // Walk descriptors only. No indexing, strings, payload reads or hashing
        // before we know that the aggregate declarations fit.
        for layer in layers {
            if layer.assets.len() > 65536 || layer.requires.len() > 128 {
                return Err(MountError::BadLayer);
            }
            self.declarations = self
                .declarations
                .checked_sub(layer.assets.len())
                .ok_or(MountError::TooLarge)?;
            for asset in layer.assets {
                if asset.path.len() > 240 {
                    return Err(MountError::BadPath);
                }
                if asset.payload.is_empty() || asset.payload.len() > (16 << 20) {
                    return Err(MountError::TooLarge);
                }
                self.path_bytes = self
                    .path_bytes
                    .checked_sub(asset.path.len())
                    .ok_or(MountError::TooLarge)?;
                self.payload_bytes = self
                    .payload_bytes
                    .checked_sub(asset.payload.len())
                    .ok_or(MountError::TooLarge)?;
            }
        }
        Ok(())
    }
}

fn feed(hash: &mut Sha256, data: &[u8]) {
    hash.update((data.len() as u64).to_le_bytes());
    hash.update(data);
}

impl<'a> Profile<'a> {
    /// Build in a private map. Publish the entire profile only on success.
    /// Layer 0 is the trusted base. This experiment permits replacement of
    /// existing graphics and data only, never promotion across resource types.
    pub fn mount(layers: &[Layer<'a>], max_bytes: usize) -> Result<Self, MountError> {
        Self::mount_with_budget(layers, MountBudget::for_payload(max_bytes))
    }

    pub fn mount_with_budget(
        layers: &[Layer<'a>],
        budget: MountBudget,
    ) -> Result<Self, MountError> {
        if layers.first().map(|l| l.id) != Some("base") || layers.len() > 128 {
            return Err(MountError::BadLayer);
        }
        budget.admit(layers)?;
        let mut files: BTreeMap<String, Entry<'a>> = BTreeMap::new();
        let mut versions = BTreeMap::new();
        let mut hash = Sha256::new();
        hash.update(b"sky-vfs-v1");
        for layer in layers {
            if layer.id.is_empty()
                || layer.id.len() > 64
                || !layer
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                || versions.contains_key(layer.id)
            {
                return Err(MountError::BadLayer);
            }
            let mut needs = BTreeSet::new();
            feed(&mut hash, layer.id.as_bytes());
            hash.update(layer.version.to_le_bytes());
            hash.update((layer.requires.len() as u32).to_le_bytes());
            for &(id, version) in layer.requires {
                if versions.get(id) != Some(&version) || !needs.insert(id) {
                    return Err(MountError::WrongDependency);
                }
                feed(&mut hash, id.as_bytes());
                hash.update(version.to_le_bytes());
            }
            versions.insert(layer.id, layer.version);
            hash.update((layer.assets.len() as u32).to_le_bytes());
            for a in layer.assets {
                let key = canonical(a.path)?.into_owned();
                match files.get(&key) {
                    Some(old)
                        if old.owner == layer.id
                            || (old.owner != "base" && !needs.contains(old.owner)) =>
                    {
                        return Err(MountError::Collision);
                    }
                    Some(old)
                        if old.kind != a.kind
                            || !matches!(old.kind, Kind::Graphics | Kind::Data) =>
                    {
                        return Err(MountError::UntrustedChange);
                    }
                    None if layer.id != "base" => return Err(MountError::UntrustedChange),
                    _ => {}
                }
                feed(&mut hash, key.as_bytes());
                hash.update([a.kind as u8]);
                feed(&mut hash, a.payload);
                files.insert(
                    key,
                    Entry {
                        owner: layer.id,
                        bytes: a.payload,
                        kind: a.kind,
                    },
                );
            }
        }
        Ok(Self {
            files,
            key: hash.finalize().into(),
        })
    }

    pub fn get(&self, path: &str) -> Result<Option<&'a [u8]>, MountError> {
        Ok(self
            .files
            .get(canonical(path)?.as_ref())
            .map(|entry| entry.bytes))
    }

    pub fn cache_key(&self) -> [u8; 32] {
        self.key
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn layer<'a>(id: &'a str, assets: &'a [Asset<'a>]) -> Layer<'a> {
        Layer {
            id,
            version: 1,
            requires: &[],
            assets,
        }
    }

    #[test]
    fn reject_aggregate_limits_before_building_or_hiding_any_entry() {
        let assets = [Asset {
            path: "a/b",
            payload: b"0",
            kind: Kind::Graphics,
        }];
        let stack = [layer("base", &assets), layer("overlay", &assets)];
        let exact = MountBudget {
            payload_bytes: 2,
            path_bytes: 6,
            declarations: 2,
        };
        let accepted = Profile::mount_with_budget(&stack, exact).unwrap();
        assert_eq!(
            accepted.cache_key(),
            Profile::mount(&stack, 2).unwrap().cache_key()
        );
        for insufficient in [
            MountBudget {
                payload_bytes: 1,
                ..exact
            },
            MountBudget {
                path_bytes: 5,
                ..exact
            },
            MountBudget {
                declarations: 1,
                ..exact
            },
        ] {
            assert_eq!(
                Profile::mount_with_budget(&stack, insufficient).unwrap_err(),
                MountError::TooLarge
            );
            assert_eq!(accepted.get("A/B").unwrap(), Some(&b"0"[..]));
        }
        assert!(matches!(canonical("a/b"), Ok(Cow::Borrowed(_))));
    }

    #[test]
    fn formatting_omits_personal_paths_content_and_cache_keys() {
        let assets = [Asset {
            path: "private-name",
            payload: &[222, 181, 173],
            kind: Kind::Data,
        }];
        let layers = [layer("base", &assets)];
        let profile = Profile::mount(&layers, 3).unwrap();
        let output = format!("{assets:?} {layers:#?} {profile:?}");
        for private in [
            "private-name",
            "base",
            "222",
            "181",
            "173",
            &format!("{:?}", profile.cache_key()),
        ] {
            assert!(!output.contains(private));
        }
    }

    #[test]
    fn rejects_platform_paths_and_aliases() {
        for p in [
            "", "/a", "C:/bad", "a\\b", "a/../x", "a/./b", "a//b", "a.", "a\0b", "a%2fb",
        ] {
            assert_eq!(canonical(p), Err(MountError::BadPath));
        }
        let base = [
            Asset {
                path: "p",
                payload: b"0",
                kind: Kind::Graphics,
            },
            Asset {
                path: "P",
                payload: b"1",
                kind: Kind::Graphics,
            },
        ];
        assert_eq!(
            Profile::mount(&[layer("base", &base)], 20).unwrap_err(),
            MountError::Collision
        );
    }

    #[test]
    fn dependency_order_replacement_and_cache_invalidation() {
        let base = [Asset {
            path: "g/tile",
            payload: b"0",
            kind: Kind::Graphics,
        }];
        let first = [Asset {
            path: "G/tile",
            payload: b"1",
            kind: Kind::Graphics,
        }];
        let second = [Asset {
            path: "g/TILE",
            payload: b"2",
            kind: Kind::Graphics,
        }];
        let mut stack = [
            layer("base", &base),
            layer("first", &first),
            layer("second", &second),
        ];
        let initial = Profile::mount(&stack[..1], 10).unwrap();
        assert_eq!(
            Profile::mount(&stack, 10).unwrap_err(),
            MountError::Collision
        );
        stack[2].requires = &[("first", 2)];
        assert_eq!(
            Profile::mount(&stack, 10).unwrap_err(),
            MountError::WrongDependency
        );
        stack[2].requires = &[("first", 1)];
        let changed = Profile::mount(&stack, 10).unwrap();
        assert_eq!(changed.get("G/TILE").unwrap(), Some(&b"2"[..]));
        assert_eq!(initial.get("g/tile").unwrap(), Some(&b"0"[..]));
        assert_ne!(initial.cache_key(), changed.cache_key());
        assert_eq!(Profile::mount(&stack, 2).unwrap_err(), MountError::TooLarge);
        stack[2].version = 2;
        assert_ne!(
            changed.cache_key(),
            Profile::mount(&stack, 10).unwrap().cache_key()
        );
        stack.swap(1, 2);
        assert_eq!(
            Profile::mount(&stack, 10).unwrap_err(),
            MountError::WrongDependency
        );
    }

    #[test]
    fn refuses_unknown_files_and_executable_reclassification() {
        for kind in [Kind::Script, Kind::Structure, Kind::Executable] {
            let base = [Asset {
                path: "code",
                payload: b"original",
                kind,
            }];
            for path in ["code", "new"] {
                let attempt = [Asset {
                    path,
                    payload: b"replacement",
                    kind: Kind::Data,
                }];
                assert_eq!(
                    Profile::mount(&[layer("base", &base), layer("mod", &attempt)], 40)
                        .unwrap_err(),
                    MountError::UntrustedChange
                );
            }
        }
    }
}
