use std::{
    error::Error,
    fmt,
    path::{Path, PathBuf},
};

use crate::{ExportContentHash, ExportContentHashAlgorithm, ExportManifest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagedAssetMountOptions {
    pub observed_content_hash: Option<String>,
    pub user_override_root: Option<PathBuf>,
    pub user_overrides_enabled: bool,
    pub patch_root: Option<PathBuf>,
    pub patches_enabled: bool,
}

impl Default for PackagedAssetMountOptions {
    fn default() -> Self {
        Self {
            observed_content_hash: None,
            user_override_root: None,
            user_overrides_enabled: false,
            patch_root: None,
            patches_enabled: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagedAssetMount {
    pub package_path: String,
    pub absolute_path: PathBuf,
    pub class: PackagedAssetMountClass,
    pub access: PackagedAssetAccess,
    pub integrity: PackagedAssetIntegrity,
}

impl PackagedAssetMount {
    pub fn is_immutable(&self) -> bool {
        self.access == PackagedAssetAccess::ImmutableReadOnly
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackagedAssetMountClass {
    BundledPackageContent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackagedAssetAccess {
    ImmutableReadOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackagedAssetIntegrity {
    NotDeclared,
    DeclaredUnchecked {
        expected: PackagedAssetExpectedHash,
    },
    Verified {
        expected: PackagedAssetExpectedHash,
        observed: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagedAssetExpectedHash {
    pub algorithm: ExportContentHashAlgorithm,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackagedAssetMountError {
    InvalidPackagePath {
        path: String,
    },
    MissingPackagedAsset {
        package_path: String,
        absolute_path: PathBuf,
    },
    InvalidHashMetadata {
        package_path: String,
        value: String,
        reason: String,
    },
    ContentHashMismatch {
        package_path: String,
        expected: String,
        observed: String,
    },
    UserOverrideRootDisabled {
        root: PathBuf,
    },
    UnsupportedPatchRoot {
        root: PathBuf,
    },
}

impl fmt::Display for PackagedAssetMountError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPackagePath { path } => write!(
                formatter,
                "packaged asset path `{path}` must be relative inside the export package"
            ),
            Self::MissingPackagedAsset {
                package_path,
                absolute_path,
            } => write!(
                formatter,
                "packaged asset `{package_path}` is missing from {}",
                absolute_path.display()
            ),
            Self::InvalidHashMetadata {
                package_path,
                value,
                reason,
            } => write!(
                formatter,
                "packaged asset `{package_path}` has invalid content hash `{value}`: {reason}"
            ),
            Self::ContentHashMismatch {
                package_path,
                expected,
                observed,
            } => write!(
                formatter,
                "packaged asset `{package_path}` content hash mismatch: expected {expected}, observed {observed}"
            ),
            Self::UserOverrideRootDisabled { root } => write!(
                formatter,
                "user override root {} is disabled for exported-game package mounts",
                root.display()
            ),
            Self::UnsupportedPatchRoot { root } => write!(
                formatter,
                "patch root {} is unsupported until patch manifests have an explicit policy",
                root.display()
            ),
        }
    }
}

impl Error for PackagedAssetMountError {}

pub fn resolve_packaged_asset_mount(
    manifest: &ExportManifest,
    package_root: impl AsRef<Path>,
    package_path: &str,
    options: &PackagedAssetMountOptions,
) -> Result<PackagedAssetMount, PackagedAssetMountError> {
    if let Some(root) = &options.user_override_root {
        if !options.user_overrides_enabled {
            return Err(PackagedAssetMountError::UserOverrideRootDisabled { root: root.clone() });
        }
    }

    if let Some(root) = &options.patch_root {
        if !options.patches_enabled {
            return Err(PackagedAssetMountError::UnsupportedPatchRoot { root: root.clone() });
        }
    }

    validate_package_path(&manifest.content_root)?;
    validate_package_path(package_path)?;

    let absolute_path = package_root
        .as_ref()
        .join(&manifest.content_root)
        .join(package_path);

    if !absolute_path.is_file() {
        return Err(PackagedAssetMountError::MissingPackagedAsset {
            package_path: package_path.to_string(),
            absolute_path,
        });
    }

    let expected_hash = expected_hash_for_path(manifest, package_path)?;
    let integrity =
        match (expected_hash, options.observed_content_hash.as_deref()) {
            (None, _) => PackagedAssetIntegrity::NotDeclared,
            (Some(expected), None) => PackagedAssetIntegrity::DeclaredUnchecked { expected },
            (Some(expected), Some(observed)) => {
                let normalized_observed = normalize_hash_value(expected.algorithm, observed)
                    .map_err(|reason| PackagedAssetMountError::InvalidHashMetadata {
                        package_path: package_path.to_string(),
                        value: observed.to_string(),
                        reason,
                    })?;

                if normalized_observed != expected.value {
                    return Err(PackagedAssetMountError::ContentHashMismatch {
                        package_path: package_path.to_string(),
                        expected: expected.value,
                        observed: normalized_observed,
                    });
                }

                PackagedAssetIntegrity::Verified {
                    expected,
                    observed: normalized_observed,
                }
            }
        };

    Ok(PackagedAssetMount {
        package_path: package_path.to_string(),
        absolute_path,
        class: PackagedAssetMountClass::BundledPackageContent,
        access: PackagedAssetAccess::ImmutableReadOnly,
        integrity,
    })
}

fn expected_hash_for_path(
    manifest: &ExportManifest,
    package_path: &str,
) -> Result<Option<PackagedAssetExpectedHash>, PackagedAssetMountError> {
    let Some(hash) = manifest
        .content_hashes
        .iter()
        .find(|hash| hash.path == package_path)
    else {
        return Ok(None);
    };

    Ok(Some(expected_hash(hash)?))
}

fn expected_hash(
    hash: &ExportContentHash,
) -> Result<PackagedAssetExpectedHash, PackagedAssetMountError> {
    let value = normalize_hash_value(hash.algorithm, &hash.value).map_err(|reason| {
        PackagedAssetMountError::InvalidHashMetadata {
            package_path: hash.path.clone(),
            value: hash.value.clone(),
            reason,
        }
    })?;

    Ok(PackagedAssetExpectedHash {
        algorithm: hash.algorithm,
        value,
    })
}

fn normalize_hash_value(
    algorithm: ExportContentHashAlgorithm,
    value: &str,
) -> Result<String, String> {
    let trimmed = value.trim();
    let hash = match algorithm {
        ExportContentHashAlgorithm::Sha256 => trimmed.strip_prefix("sha256:").unwrap_or(trimmed),
    };

    if hash.len() != 64 || !hash.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(
            "sha256 hashes must be 64 hexadecimal characters, with an optional `sha256:` prefix"
                .to_string(),
        );
    }

    Ok(hash.to_ascii_lowercase())
}

fn validate_package_path(path: &str) -> Result<(), PackagedAssetMountError> {
    if is_relative_package_path(path) {
        Ok(())
    } else {
        Err(PackagedAssetMountError::InvalidPackagePath {
            path: path.to_string(),
        })
    }
}

fn is_relative_package_path(path: &str) -> bool {
    let trimmed = path.trim();

    if trimmed != path
        || trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.as_bytes().get(1) == Some(&b':')
    {
        return false;
    }

    !trimmed
        .split(['/', '\\'])
        .any(|segment| segment.is_empty() || segment == "..")
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use crate::{sample_export_manifest, ExportContentHash, ExportContentHashAlgorithm};

    use super::*;

    #[test]
    fn bundled_export_content_mounts_as_immutable_runtime_input() {
        let root = write_package_file("packaged-mount-immutable", "asset-registry.json", b"{}");
        let manifest = sample_export_manifest();

        let mount = resolve_packaged_asset_mount(
            &manifest,
            &root,
            "asset-registry.json",
            &PackagedAssetMountOptions::default(),
        )
        .expect("asset registry should mount");
        let _ = fs::remove_dir_all(&root);

        assert_eq!(mount.class, PackagedAssetMountClass::BundledPackageContent);
        assert_eq!(mount.access, PackagedAssetAccess::ImmutableReadOnly);
        assert!(mount.is_immutable());
        assert!(mount.absolute_path.ends_with("asset-registry.json"));
        assert!(matches!(
            mount.integrity,
            PackagedAssetIntegrity::DeclaredUnchecked { .. }
        ));
    }

    #[test]
    fn missing_packaged_assets_return_runtime_error_shape() {
        let root = temp_package_root("packaged-mount-missing");
        let manifest = sample_export_manifest();

        let error = resolve_packaged_asset_mount(
            &manifest,
            &root,
            "asset-registry.json",
            &PackagedAssetMountOptions::default(),
        )
        .expect_err("missing packaged asset should fail");
        let _ = fs::remove_dir_all(&root);

        assert!(matches!(
            error,
            PackagedAssetMountError::MissingPackagedAsset {
                ref package_path,
                ..
            } if package_path == "asset-registry.json"
        ));
        assert!(error.to_string().contains("packaged asset"));
    }

    #[test]
    fn invalid_hash_metadata_is_reported_before_mounting() {
        let root = write_package_file("packaged-mount-invalid-hash", "asset-registry.json", b"{}");
        let mut manifest = sample_export_manifest();
        manifest.content_hashes[0].value = "not-a-sha".to_string();

        let error = resolve_packaged_asset_mount(
            &manifest,
            &root,
            "asset-registry.json",
            &PackagedAssetMountOptions::default(),
        )
        .expect_err("invalid hash metadata should fail");
        let _ = fs::remove_dir_all(&root);

        assert!(matches!(
            error,
            PackagedAssetMountError::InvalidHashMetadata {
                ref package_path,
                ..
            } if package_path == "asset-registry.json"
        ));
        assert!(error.to_string().contains("invalid content hash"));
    }

    #[test]
    fn content_hash_mismatches_are_reported_when_observed_hash_is_available() {
        let root = write_package_file("packaged-mount-hash-mismatch", "asset-registry.json", b"{}");
        let manifest = sample_export_manifest();
        let options = PackagedAssetMountOptions {
            observed_content_hash: Some(format!("sha256:{}", "1".repeat(64))),
            ..PackagedAssetMountOptions::default()
        };

        let error = resolve_packaged_asset_mount(&manifest, &root, "asset-registry.json", &options)
            .expect_err("hash mismatch should fail");
        let _ = fs::remove_dir_all(&root);

        assert!(matches!(
            error,
            PackagedAssetMountError::ContentHashMismatch {
                ref package_path,
                ..
            } if package_path == "asset-registry.json"
        ));
    }

    #[test]
    fn matching_observed_hash_marks_mount_verified() {
        let root = write_package_file("packaged-mount-hash-match", "asset-registry.json", b"{}");
        let manifest = sample_export_manifest();
        let expected = manifest.content_hashes[0].value.clone();
        let options = PackagedAssetMountOptions {
            observed_content_hash: Some(format!("sha256:{expected}")),
            ..PackagedAssetMountOptions::default()
        };

        let mount = resolve_packaged_asset_mount(&manifest, &root, "asset-registry.json", &options)
            .expect("matching hash should mount");
        let _ = fs::remove_dir_all(&root);

        assert!(matches!(
            mount.integrity,
            PackagedAssetIntegrity::Verified { .. }
        ));
    }

    #[test]
    fn user_override_roots_are_disabled_by_default() {
        let manifest = sample_export_manifest();
        let options = PackagedAssetMountOptions {
            user_override_root: Some(PathBuf::from("user/mods")),
            ..PackagedAssetMountOptions::default()
        };

        let error = resolve_packaged_asset_mount(
            &manifest,
            temp_package_root("packaged-mount-disabled-override"),
            "asset-registry.json",
            &options,
        )
        .expect_err("disabled override roots should fail before shadowing content");

        assert!(matches!(
            error,
            PackagedAssetMountError::UserOverrideRootDisabled { .. }
        ));
    }

    #[test]
    fn patch_roots_are_unsupported_until_patch_manifests_exist() {
        let manifest = sample_export_manifest();
        let options = PackagedAssetMountOptions {
            patch_root: Some(PathBuf::from("patches/v1")),
            ..PackagedAssetMountOptions::default()
        };

        let error = resolve_packaged_asset_mount(
            &manifest,
            temp_package_root("packaged-mount-disabled-patch"),
            "asset-registry.json",
            &options,
        )
        .expect_err("patch roots should fail before mounting content");

        assert!(matches!(
            error,
            PackagedAssetMountError::UnsupportedPatchRoot { .. }
        ));
    }

    #[test]
    fn package_content_without_hash_metadata_mounts_unchecked() {
        let root = write_package_file("packaged-mount-no-hash", "maps/village.map.json", b"{}");
        let mut manifest = sample_export_manifest();
        manifest.content_hashes = vec![ExportContentHash {
            path: "asset-registry.json".to_string(),
            algorithm: ExportContentHashAlgorithm::Sha256,
            value: "0".repeat(64),
        }];

        let mount = resolve_packaged_asset_mount(
            &manifest,
            &root,
            "maps/village.map.json",
            &PackagedAssetMountOptions::default(),
        )
        .expect("unhashed package content should still mount");
        let _ = fs::remove_dir_all(&root);

        assert_eq!(mount.integrity, PackagedAssetIntegrity::NotDeclared);
    }

    fn write_package_file(name: &str, package_path: &str, bytes: &[u8]) -> PathBuf {
        let root = temp_package_root(name);
        let path = root.join("content").join(package_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("package parent should be created");
        }
        fs::write(path, bytes).expect("package file should write");
        root
    }

    fn temp_package_root(name: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "tiles-engine-{name}-{}-{timestamp}",
            std::process::id()
        ))
    }
}
