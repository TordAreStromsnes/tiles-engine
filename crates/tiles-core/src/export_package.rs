use std::{
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    load_project, AssetFileRole, AssetKind, AssetRegistryEntry, ExportAssetBundleKind,
    ExportAssetBundleRef, ExportBuildProfile, ExportDistribution, ExportDistributionMode,
    ExportEntryPoint, ExportFeatureFlags, ExportIncludedAsset, ExportIncludedAssetFile,
    ExportLicenseOutputs, ExportManifest, ExportValidationPolicy, ASSET_REGISTRY_FILE,
    EXPORT_MANIFEST_SCHEMA_VERSION, MANIFEST_FILE,
};

pub const EXPORT_MANIFEST_FILE: &str = "tiles-export-manifest.json";
pub const DEV_EXPORT_PROFILE_DIR: &str = "dev";
pub const EXPORT_CONTENT_DIR: &str = "content";
pub const GENERATED_DIR: &str = "generated";
pub const GENERATED_ATLASES_DIR: &str = "atlases";
pub const GENERATED_RENDERER_METADATA_DIR: &str = "renderer-metadata";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevelopmentExportPackage {
    pub package_root: PathBuf,
    pub manifest_path: PathBuf,
    pub credits_path: PathBuf,
    pub licenses_path: PathBuf,
    pub content_root: PathBuf,
    pub copied_files: Vec<PathBuf>,
    pub export_manifest: ExportManifest,
    pub license_policy_records: Vec<crate::ExportLicensePolicyRecord>,
}

#[derive(Debug)]
pub enum DevelopmentExportError {
    ProjectLoad(crate::ProjectIoError),
    CreateDirectory {
        path: PathBuf,
        reason: String,
    },
    CopyFile {
        from: PathBuf,
        to: PathBuf,
        reason: String,
    },
    MissingAssetSource {
        id: String,
        path: PathBuf,
    },
    InvalidAssetSource {
        id: String,
        source: String,
    },
    MissingEntrySceneAsset,
    EntrySceneRead {
        path: PathBuf,
        reason: String,
    },
    EntrySceneJson {
        path: PathBuf,
        reason: String,
    },
    EntrySceneInvalid {
        path: PathBuf,
        reason: String,
    },
    EntrySceneMissingMap {
        scene_id: String,
    },
    ExportManifestInvalid {
        reason: String,
    },
    ExportManifestWrite {
        path: PathBuf,
        reason: String,
    },
    ExportMetadataWrite {
        path: PathBuf,
        reason: String,
    },
}

impl fmt::Display for DevelopmentExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProjectLoad(error) => write!(formatter, "failed to load project: {error}"),
            Self::CreateDirectory { path, reason } => {
                write!(
                    formatter,
                    "failed to create export directory {}: {reason}",
                    path.display()
                )
            }
            Self::CopyFile { from, to, reason } => write!(
                formatter,
                "failed to copy runtime content from {} to {}: {reason}",
                from.display(),
                to.display()
            ),
            Self::MissingAssetSource { id, path } => write!(
                formatter,
                "project asset `{id}` source was not found at {}",
                path.display()
            ),
            Self::InvalidAssetSource { id, source } => write!(
                formatter,
                "project asset `{id}` source `{source}` must stay inside the project folder"
            ),
            Self::MissingEntrySceneAsset => write!(
                formatter,
                "development export needs at least one scene asset in the asset registry"
            ),
            Self::EntrySceneRead { path, reason } => write!(
                formatter,
                "failed to read entry scene {}: {reason}",
                path.display()
            ),
            Self::EntrySceneJson { path, reason } => write!(
                formatter,
                "failed to parse entry scene {}: {reason}",
                path.display()
            ),
            Self::EntrySceneInvalid { path, reason } => write!(
                formatter,
                "entry scene {} is invalid: {reason}",
                path.display()
            ),
            Self::EntrySceneMissingMap { scene_id } => {
                write!(
                    formatter,
                    "entry scene `{scene_id}` does not declare an entry map"
                )
            }
            Self::ExportManifestInvalid { reason } => {
                write!(formatter, "generated export manifest is invalid: {reason}")
            }
            Self::ExportManifestWrite { path, reason } => write!(
                formatter,
                "failed to write export manifest {}: {reason}",
                path.display()
            ),
            Self::ExportMetadataWrite { path, reason } => write!(
                formatter,
                "failed to write export metadata {}: {reason}",
                path.display()
            ),
        }
    }
}

impl Error for DevelopmentExportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::ProjectLoad(error) => Some(error),
            _ => None,
        }
    }
}

pub fn development_export_package_root(project_root: &Path, project_id: &str) -> PathBuf {
    project_root
        .join(crate::EXPORTS_DIR)
        .join(DEV_EXPORT_PROFILE_DIR)
        .join(project_id)
}

pub fn export_development_package(
    project_root: impl AsRef<Path>,
) -> Result<DevelopmentExportPackage, DevelopmentExportError> {
    let project_root = project_root.as_ref();
    let project = load_project(project_root).map_err(DevelopmentExportError::ProjectLoad)?;
    let package_root = development_export_package_root(project_root, &project.manifest.project.id);
    let content_root = package_root.join(EXPORT_CONTENT_DIR);
    let generated_root = content_root.join(GENERATED_DIR);
    let manifest_path = package_root.join(EXPORT_MANIFEST_FILE);

    create_dir(&content_root)?;
    create_dir(generated_root.join(GENERATED_ATLASES_DIR))?;
    create_dir(generated_root.join(GENERATED_RENDERER_METADATA_DIR))?;

    let entry = load_export_entry(project_root, &project.asset_registry.assets)?;
    let mut copied_files = Vec::new();

    copy_project_file(
        project_root,
        &content_root,
        MANIFEST_FILE,
        &mut copied_files,
    )?;
    copy_project_file(
        project_root,
        &content_root,
        ASSET_REGISTRY_FILE,
        &mut copied_files,
    )?;

    for asset in &project.asset_registry.assets {
        copy_asset_source(project_root, &content_root, asset, &mut copied_files)?;
    }

    let export_manifest = ExportManifest {
        schema_version: EXPORT_MANIFEST_SCHEMA_VERSION,
        engine_version: env!("CARGO_PKG_VERSION").to_string(),
        build_profile: ExportBuildProfile::Development,
        distribution: ExportDistribution {
            project_default_mode: ExportDistributionMode::PrivatePlaytest,
            export_override_mode: None,
        },
        project: crate::ExportProjectMetadata {
            id: project.manifest.project.id.clone(),
            name: project.manifest.project.name.clone(),
            game_type_targets: project.manifest.project.game_type_targets.clone(),
        },
        entry,
        content_root: EXPORT_CONTENT_DIR.to_string(),
        asset_bundles: export_asset_bundles(&project.asset_registry.assets),
        save_namespace: project.manifest.project.id,
        feature_flags: ExportFeatureFlags {
            menus: true,
            saves: true,
            lighting: true,
            particles: true,
            online_services: false,
        },
        license_outputs: ExportLicenseOutputs::default(),
        included_assets: export_included_assets(&project.asset_registry.assets),
        validation_policy: ExportValidationPolicy::default(),
        content_hashes: Vec::new(),
    };

    export_manifest
        .validate()
        .map_err(|error| DevelopmentExportError::ExportManifestInvalid {
            reason: error.to_string(),
        })?;
    write_export_manifest(&manifest_path, &export_manifest)?;
    let license_policy_records = export_manifest.license_policy_records();
    let credits_path = package_root.join(&export_manifest.license_outputs.credits_path);
    let licenses_path = package_root.join(&export_manifest.license_outputs.licenses_path);
    write_text_file(
        &credits_path,
        &render_export_credits(&export_manifest, &license_policy_records),
    )?;
    write_text_file(
        &licenses_path,
        &render_export_licenses(&export_manifest, &license_policy_records),
    )?;

    Ok(DevelopmentExportPackage {
        package_root,
        manifest_path,
        credits_path,
        licenses_path,
        content_root,
        copied_files,
        export_manifest,
        license_policy_records,
    })
}

fn export_asset_bundles(assets: &[AssetRegistryEntry]) -> Vec<ExportAssetBundleRef> {
    let mut bundles = vec![
        ExportAssetBundleRef {
            id: "project-manifest".to_string(),
            kind: ExportAssetBundleKind::ProjectManifest,
            path: MANIFEST_FILE.to_string(),
        },
        ExportAssetBundleRef {
            id: "asset-registry".to_string(),
            kind: ExportAssetBundleKind::AssetRegistry,
            path: ASSET_REGISTRY_FILE.to_string(),
        },
    ];

    bundles.extend(assets.iter().map(|asset| ExportAssetBundleRef {
        id: format!("asset.{}", asset.id),
        kind: export_bundle_kind(&asset.kind),
        path: asset.source.clone(),
    }));

    bundles
}

fn export_included_assets(assets: &[AssetRegistryEntry]) -> Vec<ExportIncludedAsset> {
    assets
        .iter()
        .map(|asset| ExportIncludedAsset {
            asset_id: asset.id.clone(),
            name: asset.name.clone(),
            kind: asset.kind.clone(),
            files: export_included_asset_files(asset),
            provenance: asset.provenance.clone(),
            license: asset.license.clone(),
            license_status: asset.license_status.clone(),
        })
        .collect()
}

fn export_included_asset_files(asset: &AssetRegistryEntry) -> Vec<ExportIncludedAssetFile> {
    if asset.files.is_empty() {
        return vec![ExportIncludedAssetFile {
            path: asset.source.clone(),
            role: AssetFileRole::Source,
            content_hash: asset.content_hash.clone(),
        }];
    }

    asset
        .files
        .iter()
        .map(|file| ExportIncludedAssetFile {
            path: file.path.clone(),
            role: file.role.clone(),
            content_hash: file.content_hash.clone(),
        })
        .collect()
}

fn export_bundle_kind(kind: &AssetKind) -> ExportAssetBundleKind {
    match kind {
        AssetKind::Sprite
        | AssetKind::SpriteSource
        | AssetKind::SpriteFrame
        | AssetKind::TileSet
        | AssetKind::AssetPack => ExportAssetBundleKind::SpriteAssets,
        AssetKind::AnimationClip => ExportAssetBundleKind::AnimationClips,
        AssetKind::Map => ExportAssetBundleKind::Map,
        AssetKind::Scene => ExportAssetBundleKind::Scene,
        AssetKind::World | AssetKind::Dialogue | AssetKind::TriggerActions | AssetKind::Rule => {
            ExportAssetBundleKind::Rules
        }
    }
}

fn load_export_entry(
    project_root: &Path,
    assets: &[AssetRegistryEntry],
) -> Result<ExportEntryPoint, DevelopmentExportError> {
    let scene_asset = assets
        .iter()
        .find(|asset| asset.kind == AssetKind::Scene)
        .ok_or(DevelopmentExportError::MissingEntrySceneAsset)?;
    let scene_path = project_root.join(&scene_asset.source);
    let json = fs::read_to_string(&scene_path).map_err(|error| {
        DevelopmentExportError::EntrySceneRead {
            path: scene_path.clone(),
            reason: error.to_string(),
        }
    })?;
    let scene: crate::SceneDocument =
        serde_json::from_str(&json).map_err(|error| DevelopmentExportError::EntrySceneJson {
            path: scene_path.clone(),
            reason: error.to_string(),
        })?;

    scene
        .validate()
        .map_err(|error| DevelopmentExportError::EntrySceneInvalid {
            path: scene_path,
            reason: error.to_string(),
        })?;

    let map_id = scene.map_ids.first().cloned().ok_or_else(|| {
        DevelopmentExportError::EntrySceneMissingMap {
            scene_id: scene.id.clone(),
        }
    })?;

    Ok(ExportEntryPoint {
        scene_id: scene.id,
        map_id,
    })
}

fn copy_project_file(
    project_root: &Path,
    content_root: &Path,
    relative_path: &str,
    copied_files: &mut Vec<PathBuf>,
) -> Result<(), DevelopmentExportError> {
    let source = project_root.join(relative_path);
    let destination = content_root.join(relative_path);

    copy_file(&source, &destination)?;
    copied_files.push(destination);

    Ok(())
}

fn copy_asset_source(
    project_root: &Path,
    content_root: &Path,
    asset: &AssetRegistryEntry,
    copied_files: &mut Vec<PathBuf>,
) -> Result<(), DevelopmentExportError> {
    if !is_safe_project_relative_path(&asset.source) {
        return Err(DevelopmentExportError::InvalidAssetSource {
            id: asset.id.clone(),
            source: asset.source.clone(),
        });
    }

    let source = project_root.join(&asset.source);
    let destination = content_root.join(&asset.source);

    if !source.is_file() {
        return Err(DevelopmentExportError::MissingAssetSource {
            id: asset.id.clone(),
            path: source,
        });
    }

    copy_file(&source, &destination)?;
    copied_files.push(destination);

    Ok(())
}

fn copy_file(source: &Path, destination: &Path) -> Result<(), DevelopmentExportError> {
    if let Some(parent) = destination.parent() {
        create_dir(parent)?;
    }

    fs::copy(source, destination).map_err(|error| DevelopmentExportError::CopyFile {
        from: source.to_path_buf(),
        to: destination.to_path_buf(),
        reason: error.to_string(),
    })?;

    Ok(())
}

fn create_dir(path: impl AsRef<Path>) -> Result<(), DevelopmentExportError> {
    let path = path.as_ref();

    fs::create_dir_all(path).map_err(|error| DevelopmentExportError::CreateDirectory {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })
}

fn write_export_manifest(
    path: &Path,
    manifest: &ExportManifest,
) -> Result<(), DevelopmentExportError> {
    let json = serde_json::to_string_pretty(manifest).map_err(|error| {
        DevelopmentExportError::ExportManifestWrite {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }
    })?;

    fs::write(path, format!("{json}\n")).map_err(|error| {
        DevelopmentExportError::ExportManifestWrite {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }
    })
}

fn write_text_file(path: &Path, text: &str) -> Result<(), DevelopmentExportError> {
    if let Some(parent) = path.parent() {
        create_dir(parent)?;
    }

    fs::write(path, text).map_err(|error| DevelopmentExportError::ExportMetadataWrite {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })
}

fn render_export_credits(
    manifest: &ExportManifest,
    policy_records: &[crate::ExportLicensePolicyRecord],
) -> String {
    let mut output = String::new();
    output.push_str("# Credits\n\n");
    output.push_str(&format!("Project: {}\n\n", manifest.project.name));
    output.push_str(&format!(
        "Distribution mode: {}\n\n",
        distribution_mode_label(manifest.effective_distribution_mode())
    ));

    if manifest.included_assets.is_empty() {
        output.push_str("No included assets were recorded.\n");
        return output;
    }

    for asset in &manifest.included_assets {
        output.push_str(&format!("## {}\n\n", asset.name));
        output.push_str(&format!("- Asset id: `{}`\n", asset.asset_id));
        output.push_str(&format!("- Kind: {:?}\n", asset.kind));
        if let Some(provenance) = &asset.provenance {
            output.push_str(&format!(
                "- Author: {}\n",
                provenance.author.as_deref().unwrap_or("Unknown")
            ));
            if let Some(source_url) = &provenance.source_url {
                output.push_str(&format!("- Source: {source_url}\n"));
            }
            if let Some(generated_by) = &provenance.generated_by {
                output.push_str(&format!("- Generated by: {generated_by}\n"));
            }
            if let Some(generator_version) = &provenance.generator_version {
                output.push_str(&format!("- Generator version: {generator_version}\n"));
            }
            if let Some(recipe_path) = &provenance.generator_recipe_path {
                output.push_str(&format!("- Generator recipe: {recipe_path}\n"));
            }
            if let Some(derived_from) = &provenance.derived_from_asset_id {
                output.push_str(&format!("- Derived from: {derived_from}\n"));
            }
        } else {
            output.push_str("- Provenance: Missing\n");
        }
        output.push_str("- Files:\n");
        for file in &asset.files {
            output.push_str(&format!("  - `{}` ({:?})\n", file.path, file.role));
        }
        output.push('\n');
    }

    append_policy_records(&mut output, policy_records);
    output
}

fn render_export_licenses(
    manifest: &ExportManifest,
    policy_records: &[crate::ExportLicensePolicyRecord],
) -> String {
    let mut output = String::new();
    output.push_str("Tiles Engine Export Licenses\n");
    output.push_str("============================\n\n");
    output.push_str(&format!("Project: {}\n", manifest.project.name));
    output.push_str(&format!(
        "Distribution mode: {}\n\n",
        distribution_mode_label(manifest.effective_distribution_mode())
    ));

    for asset in &manifest.included_assets {
        output.push_str(&format!("Asset: {} ({})\n", asset.name, asset.asset_id));
        output.push_str(&format!("License status: {:?}\n", asset.license_status));
        if let Some(license) = &asset.license {
            output.push_str(&format!(
                "License: {} ({})\n",
                license.name.as_deref().unwrap_or("Unknown"),
                license.id.as_deref().unwrap_or("unknown")
            ));
            output.push_str(&format!(
                "Redistribution allowed: {}\n",
                option_bool_label(license.redistribution_allowed)
            ));
            output.push_str(&format!(
                "Commercial use allowed: {}\n",
                option_bool_label(license.commercial_use_allowed)
            ));
        } else {
            output.push_str("License: Missing\n");
        }
        output.push('\n');
    }

    append_policy_records(&mut output, policy_records);
    output
}

fn append_policy_records(output: &mut String, policy_records: &[crate::ExportLicensePolicyRecord]) {
    output.push_str("## Validation Policy Records\n\n");
    if policy_records.is_empty() {
        output.push_str("No license or provenance warnings were recorded.\n");
        return;
    }

    for record in policy_records {
        output.push_str(&format!(
            "- [{}] {}{}: {}\n",
            license_policy_severity_label(record.severity),
            license_policy_code_label(record.code),
            record
                .asset_id
                .as_ref()
                .map(|asset_id| format!(" for `{asset_id}`"))
                .unwrap_or_default(),
            record.message
        ));
    }
}

fn option_bool_label(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    }
}

fn distribution_mode_label(mode: crate::ExportDistributionMode) -> &'static str {
    match mode {
        crate::ExportDistributionMode::PrivatePlaytest => "private playtest",
        crate::ExportDistributionMode::InternalTeam => "internal team",
        crate::ExportDistributionMode::PublicFree => "public free",
        crate::ExportDistributionMode::PublicCommercial => "public commercial",
        crate::ExportDistributionMode::CommunityShared => "community shared",
    }
}

fn license_policy_severity_label(severity: crate::ExportLicensePolicySeverity) -> &'static str {
    match severity {
        crate::ExportLicensePolicySeverity::Warning => "warning",
        crate::ExportLicensePolicySeverity::Blocker => "blocker",
    }
}

fn license_policy_code_label(code: crate::ExportLicensePolicyCode) -> &'static str {
    match code {
        crate::ExportLicensePolicyCode::MissingLicenseMetadata => "missing license metadata",
        crate::ExportLicensePolicyCode::MissingProvenance => "missing provenance",
        crate::ExportLicensePolicyCode::RedistributionNotAllowed => "redistribution not allowed",
        crate::ExportLicensePolicyCode::CommercialUseNotAllowedForDistribution => {
            "commercial use not allowed for distribution"
        }
    }
}

fn is_safe_project_relative_path(path: &str) -> bool {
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
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::{
        sample_village_map, sample_village_scene, save_project, AssetKind, AssetLicenseMetadata,
        AssetLicenseStatus, AssetProvenance, AssetRegistryEntry, TilesProject,
    };

    use super::*;

    #[test]
    fn development_export_path_is_deterministic() {
        let root = Path::new("starter.tilesproj");

        assert_eq!(
            development_export_package_root(root, "starter-village"),
            Path::new("starter.tilesproj")
                .join("exports")
                .join("dev")
                .join("starter-village")
        );
    }

    #[test]
    fn export_development_package_creates_runtime_content_and_manifest() {
        let project_root = write_sample_project("export-package");
        let package =
            export_development_package(&project_root).expect("development export should succeed");
        let manifest: ExportManifest = serde_json::from_str(
            &fs::read_to_string(&package.manifest_path).expect("manifest should read"),
        )
        .expect("export manifest should deserialize");

        assert_eq!(manifest.entry.scene_id, "scene.village-preview");
        assert_eq!(manifest.entry.map_id, "map.village");
        assert_eq!(manifest.content_root, "content");
        assert_eq!(
            manifest.effective_distribution_mode(),
            ExportDistributionMode::PrivatePlaytest
        );
        assert_eq!(manifest.license_outputs.licenses_path, "LICENSES.txt");
        assert_eq!(manifest.included_assets.len(), 2);
        assert!(manifest
            .license_policy_records()
            .iter()
            .any(|record| record.code == crate::ExportLicensePolicyCode::MissingLicenseMetadata));
        assert_eq!(
            package
                .manifest_path
                .file_name()
                .and_then(|name| name.to_str()),
            Some(EXPORT_MANIFEST_FILE)
        );
        assert!(package.credits_path.is_file());
        assert!(package.licenses_path.is_file());
        let credits = fs::read_to_string(&package.credits_path).expect("credits should read");
        let licenses = fs::read_to_string(&package.licenses_path).expect("licenses should read");
        assert!(credits.contains("Entry Scene"));
        assert!(licenses.contains("missing license metadata"));
        assert!(package.content_root.join(MANIFEST_FILE).is_file());
        assert!(package.content_root.join(ASSET_REGISTRY_FILE).is_file());
        assert!(package
            .content_root
            .join("scenes/village.scene.json")
            .is_file());
        assert!(package.content_root.join("maps/village.map.json").is_file());
        assert!(package.content_root.join("generated/atlases").is_dir());
        assert!(package
            .content_root
            .join("generated/renderer-metadata")
            .is_dir());
        assert!(package
            .copied_files
            .iter()
            .any(|path| path.ends_with("scenes/village.scene.json")));

        let _ = fs::remove_dir_all(&project_root);
    }

    #[test]
    fn export_development_package_writes_provenance_and_license_outputs() {
        let project_root = temp_project_root("export-provenance-license-output");
        let mut project = TilesProject::starter("starter-village", "Starter Village");
        let mut scene_asset = AssetRegistryEntry::new(
            "scene.entry",
            "Entry Scene",
            AssetKind::Scene,
            "scenes/village.scene.json",
            vec!["entry".to_string()],
        );
        scene_asset.provenance = Some(AssetProvenance {
            author: Some("Test Author".to_string()),
            source_url: Some("https://example.test/entry-scene".to_string()),
            created_with_tiles_version: Some("0.1.0".to_string()),
            derived_from_asset_id: Some("template.scene.entry".to_string()),
            derived_from_version: Some("1".to_string()),
            generated_by: Some("tiles-engine.test-scene-generator.v0".to_string()),
            generator_version: Some("2".to_string()),
            seed: Some("export-output-seed".to_string()),
            generator_recipe_id: Some("generator-recipe.entry-scene".to_string()),
            generator_recipe_path: Some("generators/entry-scene.recipe.json".to_string()),
            generator_parameters_hash: Some("fnv1a64:entry-scene".to_string()),
        });
        scene_asset.license = Some(AssetLicenseMetadata {
            id: Some("CC-BY-4.0".to_string()),
            name: Some("Creative Commons Attribution 4.0".to_string()),
            commercial_use_allowed: Some(true),
            redistribution_allowed: Some(true),
        });
        scene_asset.license_status = AssetLicenseStatus::Complete;
        project.asset_registry.assets = vec![
            scene_asset,
            AssetRegistryEntry::new(
                "map.village",
                "Village Map",
                AssetKind::Map,
                "maps/village.map.json",
                vec!["entry".to_string()],
            ),
        ];
        save_project(&project, &project_root).expect("project should save");
        fs::create_dir_all(project_root.join("scenes")).expect("scenes dir should exist");
        fs::create_dir_all(project_root.join("maps")).expect("maps dir should exist");
        write_json(
            project_root.join("scenes/village.scene.json"),
            &sample_village_scene(),
        );
        write_json(
            project_root.join("maps/village.map.json"),
            &sample_village_map(),
        );

        let package =
            export_development_package(&project_root).expect("development export should succeed");
        let credits = fs::read_to_string(&package.credits_path).expect("credits should read");
        let licenses = fs::read_to_string(&package.licenses_path).expect("licenses should read");
        let _ = fs::remove_dir_all(&project_root);

        assert!(credits.contains("- Author: Test Author"));
        assert!(credits.contains("- Source: https://example.test/entry-scene"));
        assert!(credits.contains("- Generated by: tiles-engine.test-scene-generator.v0"));
        assert!(credits.contains("- Generator version: 2"));
        assert!(credits.contains("- Generator recipe: generators/entry-scene.recipe.json"));
        assert!(credits.contains("- Derived from: template.scene.entry"));
        assert!(licenses.contains("License: Creative Commons Attribution 4.0 (CC-BY-4.0)"));
        assert!(licenses.contains("Redistribution allowed: yes"));
        assert!(licenses.contains("Commercial use allowed: yes"));
    }

    #[test]
    fn export_development_package_reports_missing_asset_source() {
        let project_root = temp_project_root("export-missing-source");
        let mut project = TilesProject::starter("starter-village", "Starter Village");
        project.asset_registry.assets.push(AssetRegistryEntry::new(
            "scene.entry",
            "Entry Scene",
            AssetKind::Scene,
            "scenes/missing.scene.json",
            Vec::new(),
        ));
        save_project(&project, &project_root).expect("project should save");

        let error = export_development_package(&project_root)
            .expect_err("missing scene file should fail export");
        let _ = fs::remove_dir_all(&project_root);

        assert!(matches!(
            error,
            DevelopmentExportError::EntrySceneRead { .. }
        ));
        assert!(error.to_string().contains("entry scene"));
    }

    #[test]
    fn export_development_package_blocks_hard_license_violations() {
        let project_root = write_sample_project("export-license-blocker");
        let mut project = TilesProject::starter("starter-village", "Starter Village");
        let mut scene_asset = AssetRegistryEntry::new(
            "scene.entry",
            "Entry Scene",
            AssetKind::Scene,
            "scenes/village.scene.json",
            vec!["entry".to_string()],
        );
        scene_asset.license = Some(AssetLicenseMetadata {
            id: Some("NO-REDIST".to_string()),
            name: Some("No Redistribution Test License".to_string()),
            commercial_use_allowed: Some(true),
            redistribution_allowed: Some(false),
        });
        scene_asset.license_status = AssetLicenseStatus::Restricted;
        project.asset_registry.assets = vec![
            scene_asset,
            AssetRegistryEntry::new(
                "map.village",
                "Village Map",
                AssetKind::Map,
                "maps/village.map.json",
                vec!["entry".to_string()],
            ),
        ];
        save_project(&project, &project_root).expect("project should save");

        let error = export_development_package(&project_root)
            .expect_err("hard license violation should block export");
        let _ = fs::remove_dir_all(&project_root);

        assert!(matches!(
            error,
            DevelopmentExportError::ExportManifestInvalid { .. }
        ));
        assert!(error.to_string().contains("redistribution"));
    }

    fn write_sample_project(name: &str) -> PathBuf {
        let project_root = temp_project_root(name);
        let mut project = TilesProject::starter("starter-village", "Starter Village");
        project.asset_registry.assets = vec![
            AssetRegistryEntry::new(
                "scene.entry",
                "Entry Scene",
                AssetKind::Scene,
                "scenes/village.scene.json",
                vec!["entry".to_string()],
            ),
            AssetRegistryEntry::new(
                "map.village",
                "Village Map",
                AssetKind::Map,
                "maps/village.map.json",
                vec!["entry".to_string()],
            ),
        ];

        save_project(&project, &project_root).expect("project should save");
        fs::create_dir_all(project_root.join("scenes")).expect("scenes dir should exist");
        fs::create_dir_all(project_root.join("maps")).expect("maps dir should exist");
        write_json(
            project_root.join("scenes/village.scene.json"),
            &sample_village_scene(),
        );
        write_json(
            project_root.join("maps/village.map.json"),
            &sample_village_map(),
        );

        project_root
    }

    fn write_json(path: impl AsRef<Path>, value: &impl Serialize) {
        let json = serde_json::to_vec_pretty(value).expect("json should serialize");
        fs::write(path, json).expect("json fixture should write");
    }

    fn temp_project_root(name: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "tiles-engine-{name}-{}-{timestamp}.tilesproj",
            std::process::id()
        ))
    }
}
