use std::{collections::HashSet, error::Error, fmt};

use serde::{Deserialize, Serialize};

pub const EXPORT_MANIFEST_SCHEMA_VERSION: u32 = 0;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportManifest {
    pub schema_version: u32,
    pub engine_version: String,
    pub build_profile: ExportBuildProfile,
    #[serde(default)]
    pub distribution: ExportDistribution,
    pub project: ExportProjectMetadata,
    pub entry: ExportEntryPoint,
    pub content_root: String,
    pub asset_bundles: Vec<ExportAssetBundleRef>,
    pub save_namespace: String,
    pub feature_flags: ExportFeatureFlags,
    #[serde(default)]
    pub license_outputs: ExportLicenseOutputs,
    #[serde(default)]
    pub included_assets: Vec<ExportIncludedAsset>,
    #[serde(default)]
    pub validation_policy: ExportValidationPolicy,
    #[serde(default)]
    pub content_hashes: Vec<ExportContentHash>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportBuildProfile {
    Development,
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportDistributionMode {
    PrivatePlaytest,
    InternalTeam,
    PublicFree,
    PublicCommercial,
    CommunityShared,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDistribution {
    pub project_default_mode: ExportDistributionMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export_override_mode: Option<ExportDistributionMode>,
}

impl Default for ExportDistribution {
    fn default() -> Self {
        Self {
            project_default_mode: ExportDistributionMode::PrivatePlaytest,
            export_override_mode: None,
        }
    }
}

impl ExportDistribution {
    pub fn effective_mode(&self) -> ExportDistributionMode {
        self.export_override_mode
            .unwrap_or(self.project_default_mode)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProjectMetadata {
    pub id: String,
    pub name: String,
    pub game_type_targets: Vec<crate::GameTypeTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportEntryPoint {
    pub scene_id: String,
    pub map_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssetBundleRef {
    pub id: String,
    pub kind: ExportAssetBundleKind,
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportAssetBundleKind {
    ProjectManifest,
    AssetRegistry,
    Scene,
    Map,
    SpriteAssets,
    AnimationClips,
    TextureAtlas,
    RendererMetadata,
    Rules,
    Menus,
    Materials,
    Lights,
    Particles,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportFeatureFlags {
    pub menus: bool,
    pub saves: bool,
    pub lighting: bool,
    pub particles: bool,
    pub online_services: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportContentHash {
    pub path: String,
    pub algorithm: ExportContentHashAlgorithm,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportContentHashAlgorithm {
    Sha256,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportLicenseOutputs {
    pub credits_path: String,
    pub licenses_path: String,
    pub include_machine_readable_manifest: bool,
}

impl Default for ExportLicenseOutputs {
    fn default() -> Self {
        Self {
            credits_path: "CREDITS.md".to_string(),
            licenses_path: "LICENSES.txt".to_string(),
            include_machine_readable_manifest: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportIncludedAsset {
    pub asset_id: String,
    pub name: String,
    pub kind: crate::AssetKind,
    pub files: Vec<ExportIncludedAssetFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<crate::AssetProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<crate::AssetLicenseMetadata>,
    #[serde(default)]
    pub license_status: crate::AssetLicenseStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportIncludedAssetFile {
    pub path: String,
    pub role: crate::AssetFileRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportValidationPolicy {
    pub warn_by_default: bool,
    pub hard_blockers: Vec<ExportLicensePolicyCode>,
}

impl Default for ExportValidationPolicy {
    fn default() -> Self {
        Self {
            warn_by_default: true,
            hard_blockers: vec![
                ExportLicensePolicyCode::RedistributionNotAllowed,
                ExportLicensePolicyCode::CommercialUseNotAllowedForDistribution,
            ],
        }
    }
}

impl ExportValidationPolicy {
    fn severity_for(&self, code: ExportLicensePolicyCode) -> ExportLicensePolicySeverity {
        if self.hard_blockers.contains(&code) {
            ExportLicensePolicySeverity::Blocker
        } else {
            ExportLicensePolicySeverity::Warning
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportLicensePolicyCode {
    MissingLicenseMetadata,
    MissingProvenance,
    RedistributionNotAllowed,
    CommercialUseNotAllowedForDistribution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportLicensePolicySeverity {
    Warning,
    Blocker,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportLicensePolicyRecord {
    pub code: ExportLicensePolicyCode,
    pub severity: ExportLicensePolicySeverity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportManifestValidationError {
    UnsupportedSchemaVersion {
        actual: u32,
    },
    EmptyField {
        owner: String,
        field: &'static str,
    },
    EmptyGameTypeTargets {
        project_id: String,
    },
    EmptyAssetBundles,
    DuplicateAssetBundleId {
        id: String,
    },
    InvalidRelativePath {
        owner: String,
        path: String,
    },
    InvalidSaveNamespace {
        save_namespace: String,
    },
    DuplicateIncludedAssetId {
        asset_id: String,
    },
    EmptyIncludedAssetFiles {
        asset_id: String,
    },
    DuplicateLicensePolicyCode {
        code: ExportLicensePolicyCode,
    },
    LicensePolicyBlocker {
        code: ExportLicensePolicyCode,
        asset_id: Option<String>,
        message: String,
    },
}

impl fmt::Display for ExportManifestValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion { actual } => write!(
                formatter,
                "unsupported export manifest schema version {actual}; expected {EXPORT_MANIFEST_SCHEMA_VERSION}"
            ),
            Self::EmptyField { owner, field } => {
                write!(formatter, "{owner} field `{field}` must not be empty")
            }
            Self::EmptyGameTypeTargets { project_id } => write!(
                formatter,
                "export manifest project `{project_id}` needs at least one game type target"
            ),
            Self::EmptyAssetBundles => {
                write!(formatter, "export manifest needs at least one asset bundle")
            }
            Self::DuplicateAssetBundleId { id } => {
                write!(formatter, "duplicate export asset bundle id `{id}`")
            }
            Self::InvalidRelativePath { owner, path } => write!(
                formatter,
                "{owner} path `{path}` must be relative inside the export package"
            ),
            Self::InvalidSaveNamespace { save_namespace } => write!(
                formatter,
                "save namespace `{save_namespace}` must use letters, numbers, dot, hyphen, or underscore"
            ),
            Self::DuplicateIncludedAssetId { asset_id } => {
                write!(formatter, "duplicate included export asset id `{asset_id}`")
            }
            Self::EmptyIncludedAssetFiles { asset_id } => write!(
                formatter,
                "included export asset `{asset_id}` needs at least one shipped file"
            ),
            Self::DuplicateLicensePolicyCode { code } => {
                write!(formatter, "duplicate export license policy code `{code:?}`")
            }
            Self::LicensePolicyBlocker {
                code,
                asset_id,
                message,
            } => write!(
                formatter,
                "export license policy blocker {code:?}{}: {message}",
                asset_id
                    .as_ref()
                    .map(|id| format!(" for asset `{id}`"))
                    .unwrap_or_default()
            ),
        }
    }
}

impl Error for ExportManifestValidationError {}

impl ExportManifest {
    pub fn validate(&self) -> Result<(), ExportManifestValidationError> {
        if self.schema_version != EXPORT_MANIFEST_SCHEMA_VERSION {
            return Err(ExportManifestValidationError::UnsupportedSchemaVersion {
                actual: self.schema_version,
            });
        }

        validate_required_text("export manifest", "engineVersion", &self.engine_version)?;
        self.project.validate()?;
        self.entry.validate()?;
        validate_package_path("export manifest contentRoot", &self.content_root)?;
        validate_save_namespace(&self.save_namespace)?;
        validate_asset_bundles(&self.asset_bundles)?;
        self.license_outputs.validate()?;
        validate_included_assets(&self.included_assets)?;
        self.validation_policy.validate()?;
        validate_content_hashes(&self.content_hashes)?;
        validate_license_policy_records(&self.license_policy_records())?;

        Ok(())
    }

    pub fn effective_distribution_mode(&self) -> ExportDistributionMode {
        self.distribution.effective_mode()
    }

    pub fn license_policy_records(&self) -> Vec<ExportLicensePolicyRecord> {
        let distribution_mode = self.effective_distribution_mode();
        let mut records = Vec::new();

        for asset in &self.included_assets {
            if asset.license.is_none()
                || matches!(
                    asset.license_status,
                    crate::AssetLicenseStatus::Unknown | crate::AssetLicenseStatus::Incomplete
                )
            {
                records.push(ExportLicensePolicyRecord {
                    code: ExportLicensePolicyCode::MissingLicenseMetadata,
                    severity: self
                        .validation_policy
                        .severity_for(ExportLicensePolicyCode::MissingLicenseMetadata),
                    asset_id: Some(asset.asset_id.clone()),
                    message: "Asset license metadata is missing or incomplete.".to_string(),
                });
            }

            if asset.provenance.is_none() {
                records.push(ExportLicensePolicyRecord {
                    code: ExportLicensePolicyCode::MissingProvenance,
                    severity: self
                        .validation_policy
                        .severity_for(ExportLicensePolicyCode::MissingProvenance),
                    asset_id: Some(asset.asset_id.clone()),
                    message: "Asset provenance is missing.".to_string(),
                });
            }

            if let Some(license) = &asset.license {
                if license.redistribution_allowed == Some(false) {
                    records.push(ExportLicensePolicyRecord {
                        code: ExportLicensePolicyCode::RedistributionNotAllowed,
                        severity: self
                            .validation_policy
                            .severity_for(ExportLicensePolicyCode::RedistributionNotAllowed),
                        asset_id: Some(asset.asset_id.clone()),
                        message: "Asset license explicitly disallows redistribution.".to_string(),
                    });
                }

                if distribution_mode == ExportDistributionMode::PublicCommercial
                    && license.commercial_use_allowed == Some(false)
                {
                    records.push(ExportLicensePolicyRecord {
                        code: ExportLicensePolicyCode::CommercialUseNotAllowedForDistribution,
                        severity: self.validation_policy.severity_for(
                            ExportLicensePolicyCode::CommercialUseNotAllowedForDistribution,
                        ),
                        asset_id: Some(asset.asset_id.clone()),
                        message: "Commercial export mode is incompatible with this asset license."
                            .to_string(),
                    });
                }
            }
        }

        records
    }
}

impl ExportProjectMetadata {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        validate_required_text("export project", "id", &self.id)?;
        validate_required_text("export project", "name", &self.name)?;

        if self.game_type_targets.is_empty() {
            return Err(ExportManifestValidationError::EmptyGameTypeTargets {
                project_id: self.id.clone(),
            });
        }

        Ok(())
    }
}

impl ExportEntryPoint {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        validate_required_text("export entry", "sceneId", &self.scene_id)?;
        validate_required_text("export entry", "mapId", &self.map_id)
    }
}

impl ExportAssetBundleRef {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        validate_required_text("export asset bundle", "id", &self.id)?;
        validate_package_path(&format!("export asset bundle `{}`", self.id), &self.path)
    }
}

impl ExportContentHash {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        validate_package_path("export content hash", &self.path)?;
        validate_required_text("export content hash", "value", &self.value)
    }
}

impl ExportLicenseOutputs {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        validate_package_path("export credits output", &self.credits_path)?;
        validate_package_path("export licenses output", &self.licenses_path)
    }
}

impl ExportIncludedAsset {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        validate_required_text("included export asset", "assetId", &self.asset_id)?;
        validate_required_text("included export asset", "name", &self.name)?;

        if self.files.is_empty() {
            return Err(ExportManifestValidationError::EmptyIncludedAssetFiles {
                asset_id: self.asset_id.clone(),
            });
        }

        for file in &self.files {
            file.validate(&self.asset_id)?;
        }

        Ok(())
    }
}

impl ExportIncludedAssetFile {
    fn validate(&self, asset_id: &str) -> Result<(), ExportManifestValidationError> {
        validate_package_path(format!("included export asset `{asset_id}`"), &self.path)?;
        if let Some(hash) = &self.content_hash {
            validate_required_text(
                format!("included export asset `{asset_id}` file"),
                "contentHash",
                hash,
            )?;
        }

        Ok(())
    }
}

impl ExportValidationPolicy {
    fn validate(&self) -> Result<(), ExportManifestValidationError> {
        let mut seen = HashSet::new();

        for code in &self.hard_blockers {
            if !seen.insert(*code) {
                return Err(ExportManifestValidationError::DuplicateLicensePolicyCode {
                    code: *code,
                });
            }
        }

        Ok(())
    }
}

pub fn sample_export_manifest() -> ExportManifest {
    ExportManifest {
        schema_version: EXPORT_MANIFEST_SCHEMA_VERSION,
        engine_version: env!("CARGO_PKG_VERSION").to_string(),
        build_profile: ExportBuildProfile::Development,
        distribution: ExportDistribution {
            project_default_mode: ExportDistributionMode::PublicFree,
            export_override_mode: None,
        },
        project: ExportProjectMetadata {
            id: "starter-village".to_string(),
            name: "Starter Village".to_string(),
            game_type_targets: vec![
                crate::GameTypeTarget::TopDown,
                crate::GameTypeTarget::SideScroller,
            ],
        },
        entry: ExportEntryPoint {
            scene_id: "scene.village-preview".to_string(),
            map_id: "map.village".to_string(),
        },
        content_root: "content".to_string(),
        asset_bundles: vec![
            ExportAssetBundleRef {
                id: "project-manifest".to_string(),
                kind: ExportAssetBundleKind::ProjectManifest,
                path: "manifest.json".to_string(),
            },
            ExportAssetBundleRef {
                id: "asset-registry".to_string(),
                kind: ExportAssetBundleKind::AssetRegistry,
                path: "asset-registry.json".to_string(),
            },
            ExportAssetBundleRef {
                id: "entry-scene".to_string(),
                kind: ExportAssetBundleKind::Scene,
                path: "scenes/village.scene.json".to_string(),
            },
            ExportAssetBundleRef {
                id: "entry-map".to_string(),
                kind: ExportAssetBundleKind::Map,
                path: "maps/village.map.json".to_string(),
            },
            ExportAssetBundleRef {
                id: "starter-atlas".to_string(),
                kind: ExportAssetBundleKind::TextureAtlas,
                path: "generated/atlases/starter-atlas.json".to_string(),
            },
        ],
        save_namespace: "starter-village".to_string(),
        feature_flags: ExportFeatureFlags {
            menus: true,
            saves: true,
            lighting: true,
            particles: true,
            online_services: false,
        },
        license_outputs: ExportLicenseOutputs::default(),
        included_assets: vec![
            ExportIncludedAsset {
                asset_id: "sprite.hero.generated-placeholder".to_string(),
                name: "Generated Placeholder Hero".to_string(),
                kind: crate::AssetKind::SpriteSource,
                files: vec![
                    ExportIncludedAssetFile {
                        path: "assets/generated/placeholder-hero.png".to_string(),
                        role: crate::AssetFileRole::Source,
                        content_hash: Some("sha256:placeholder-hero-png".to_string()),
                    },
                    ExportIncludedAssetFile {
                        path: "generators/placeholder-hero.generator-recipe.json".to_string(),
                        role: crate::AssetFileRole::GeneratedRecipe,
                        content_hash: Some("sha256:placeholder-hero-recipe".to_string()),
                    },
                ],
                provenance: Some(crate::AssetProvenance {
                    author: Some("Tiles Engine".to_string()),
                    source_url: None,
                    created_with_tiles_version: Some(env!("CARGO_PKG_VERSION").to_string()),
                    derived_from_asset_id: None,
                    derived_from_version: None,
                    generated_by: Some("tiles-engine.starter.placeholder-character.v0".to_string()),
                    generator_version: Some("0".to_string()),
                    seed: Some("placeholder-hero-001".to_string()),
                    generator_recipe_id: Some("generator-recipe.placeholder-hero".to_string()),
                    generator_recipe_path: Some(
                        "generators/placeholder-hero.generator-recipe.json".to_string(),
                    ),
                    generator_parameters_hash: Some("fnv1a64:placeholder".to_string()),
                }),
                license: Some(crate::AssetLicenseMetadata {
                    id: Some("CC0-1.0".to_string()),
                    name: Some("Creative Commons Zero v1.0 Universal".to_string()),
                    commercial_use_allowed: Some(true),
                    redistribution_allowed: Some(true),
                }),
                license_status: crate::AssetLicenseStatus::Complete,
            },
            ExportIncludedAsset {
                asset_id: "rule.starter.terrain-auto-tiles".to_string(),
                name: "Starter Terrain Auto-Tile Rules".to_string(),
                kind: crate::AssetKind::Rule,
                files: vec![
                    ExportIncludedAssetFile {
                        path: "rules/starter-terrain.auto-tile-rules.json".to_string(),
                        role: crate::AssetFileRole::Metadata,
                        content_hash: Some("sha256:starter-terrain-rules".to_string()),
                    },
                    ExportIncludedAssetFile {
                        path: "assets/generated/starter-terrain.png".to_string(),
                        role: crate::AssetFileRole::Source,
                        content_hash: Some("sha256:starter-terrain-png".to_string()),
                    },
                ],
                provenance: Some(crate::AssetProvenance {
                    author: Some("Tiles Engine".to_string()),
                    source_url: None,
                    created_with_tiles_version: Some(env!("CARGO_PKG_VERSION").to_string()),
                    derived_from_asset_id: Some("template.top-down-adventure.starter".to_string()),
                    derived_from_version: Some("0".to_string()),
                    generated_by: Some("tiles-engine.starter.terrain.v0".to_string()),
                    generator_version: Some("0".to_string()),
                    seed: Some("starter-village-terrain-001".to_string()),
                    generator_recipe_id: Some(
                        "generator-recipe.starter-terrain.village".to_string(),
                    ),
                    generator_recipe_path: Some(
                        "generators/starter-terrain.generator-recipe.json".to_string(),
                    ),
                    generator_parameters_hash: Some("fnv1a64:terrain".to_string()),
                }),
                license: Some(crate::AssetLicenseMetadata {
                    id: Some("CC0-1.0".to_string()),
                    name: Some("Creative Commons Zero v1.0 Universal".to_string()),
                    commercial_use_allowed: Some(true),
                    redistribution_allowed: Some(true),
                }),
                license_status: crate::AssetLicenseStatus::Complete,
            },
        ],
        validation_policy: ExportValidationPolicy::default(),
        content_hashes: vec![ExportContentHash {
            path: "asset-registry.json".to_string(),
            algorithm: ExportContentHashAlgorithm::Sha256,
            value: "0000000000000000000000000000000000000000000000000000000000000000".to_string(),
        }],
    }
}

fn validate_asset_bundles(
    bundles: &[ExportAssetBundleRef],
) -> Result<(), ExportManifestValidationError> {
    if bundles.is_empty() {
        return Err(ExportManifestValidationError::EmptyAssetBundles);
    }

    let mut seen_ids = HashSet::new();

    for bundle in bundles {
        bundle.validate()?;

        if !seen_ids.insert(bundle.id.as_str()) {
            return Err(ExportManifestValidationError::DuplicateAssetBundleId {
                id: bundle.id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_content_hashes(
    hashes: &[ExportContentHash],
) -> Result<(), ExportManifestValidationError> {
    for hash in hashes {
        hash.validate()?;
    }

    Ok(())
}

fn validate_included_assets(
    assets: &[ExportIncludedAsset],
) -> Result<(), ExportManifestValidationError> {
    let mut seen_ids = HashSet::new();

    for asset in assets {
        asset.validate()?;

        if !seen_ids.insert(asset.asset_id.as_str()) {
            return Err(ExportManifestValidationError::DuplicateIncludedAssetId {
                asset_id: asset.asset_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_license_policy_records(
    records: &[ExportLicensePolicyRecord],
) -> Result<(), ExportManifestValidationError> {
    if let Some(record) = records
        .iter()
        .find(|record| record.severity == ExportLicensePolicySeverity::Blocker)
    {
        return Err(ExportManifestValidationError::LicensePolicyBlocker {
            code: record.code,
            asset_id: record.asset_id.clone(),
            message: record.message.clone(),
        });
    }

    Ok(())
}

fn validate_required_text(
    owner: impl Into<String>,
    field: &'static str,
    value: &str,
) -> Result<(), ExportManifestValidationError> {
    if value.trim().is_empty() {
        return Err(ExportManifestValidationError::EmptyField {
            owner: owner.into(),
            field,
        });
    }

    Ok(())
}

fn validate_package_path(
    owner: impl Into<String>,
    path: &str,
) -> Result<(), ExportManifestValidationError> {
    if !is_relative_package_path(path) {
        return Err(ExportManifestValidationError::InvalidRelativePath {
            owner: owner.into(),
            path: path.to_string(),
        });
    }

    Ok(())
}

fn validate_save_namespace(save_namespace: &str) -> Result<(), ExportManifestValidationError> {
    if save_namespace.trim().is_empty()
        || !save_namespace.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
    {
        return Err(ExportManifestValidationError::InvalidSaveNamespace {
            save_namespace: save_namespace.to_string(),
        });
    }

    Ok(())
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
    use serde_json::Value;

    use super::*;

    #[test]
    fn sample_export_manifest_validates() {
        sample_export_manifest()
            .validate()
            .expect("sample export manifest should validate");
    }

    #[test]
    fn sample_export_manifest_round_trips_json() {
        let manifest = sample_export_manifest();
        let json = serde_json::to_string_pretty(&manifest).expect("manifest should serialize");
        let loaded: ExportManifest =
            serde_json::from_str(&json).expect("manifest should deserialize");

        assert_eq!(loaded, manifest);
    }

    #[test]
    fn sample_export_manifest_file_validates() {
        let manifest: ExportManifest = serde_json::from_str(include_str!(
            "../../../samples/exports/starter.export-manifest.json"
        ))
        .expect("export manifest sample should deserialize");

        manifest
            .validate()
            .expect("export manifest sample should validate");
        assert_eq!(manifest.entry.scene_id, "scene.village-preview");
        assert_eq!(manifest.entry.map_id, "map.village");
        assert_eq!(manifest.content_root, "content");
        assert!(manifest.feature_flags.saves);
        assert_eq!(
            manifest.effective_distribution_mode(),
            ExportDistributionMode::PublicFree
        );
        assert_eq!(manifest.license_outputs.credits_path, "CREDITS.md");
        assert!(manifest
            .included_assets
            .iter()
            .any(|asset| asset.asset_id == "sprite.hero.generated-placeholder"));
        assert!(manifest.license_policy_records().is_empty());
    }

    #[test]
    fn validation_rejects_absolute_or_parent_paths() {
        let mut manifest = sample_export_manifest();
        manifest.content_root = "/outside".to_string();

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::InvalidRelativePath { .. })
        ));

        let mut manifest = sample_export_manifest();
        manifest.asset_bundles[0].path = "../asset-registry.json".to_string();

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::InvalidRelativePath { .. })
        ));
    }

    #[test]
    fn validation_rejects_duplicate_bundle_ids() {
        let mut manifest = sample_export_manifest();
        manifest.asset_bundles[1].id = manifest.asset_bundles[0].id.clone();

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::DuplicateAssetBundleId { id })
                if id == "project-manifest"
        ));
    }

    #[test]
    fn validation_rejects_empty_save_namespace() {
        let mut manifest = sample_export_manifest();
        manifest.save_namespace = "starter village".to_string();

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::InvalidSaveNamespace { .. })
        ));
    }

    #[test]
    fn license_policy_warns_for_missing_license_or_provenance() {
        let mut manifest = sample_export_manifest();
        manifest.included_assets[0].license = None;
        manifest.included_assets[0].license_status = crate::AssetLicenseStatus::Incomplete;
        manifest.included_assets[1].provenance = None;

        let records = manifest.license_policy_records();

        assert!(records.iter().any(|record| {
            record.code == ExportLicensePolicyCode::MissingLicenseMetadata
                && record.severity == ExportLicensePolicySeverity::Warning
        }));
        assert!(records.iter().any(|record| {
            record.code == ExportLicensePolicyCode::MissingProvenance
                && record.severity == ExportLicensePolicySeverity::Warning
        }));
        manifest
            .validate()
            .expect("warn-only license records should not block export");
    }

    #[test]
    fn license_policy_blocks_explicit_redistribution_denial() {
        let mut manifest = sample_export_manifest();
        manifest.included_assets[0]
            .license
            .as_mut()
            .expect("sample has license")
            .redistribution_allowed = Some(false);

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::LicensePolicyBlocker {
                code: ExportLicensePolicyCode::RedistributionNotAllowed,
                ..
            })
        ));
    }

    #[test]
    fn license_policy_blocks_commercial_export_when_asset_disallows_commercial_use() {
        let mut manifest = sample_export_manifest();
        manifest.distribution.project_default_mode = ExportDistributionMode::PublicCommercial;
        manifest.included_assets[0]
            .license
            .as_mut()
            .expect("sample has license")
            .commercial_use_allowed = Some(false);

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::LicensePolicyBlocker {
                code: ExportLicensePolicyCode::CommercialUseNotAllowedForDistribution,
                ..
            })
        ));
    }

    #[test]
    fn license_policy_uses_export_time_distribution_override() {
        let mut manifest = sample_export_manifest();
        manifest.distribution.project_default_mode = ExportDistributionMode::PrivatePlaytest;
        manifest.distribution.export_override_mode = Some(ExportDistributionMode::PublicCommercial);
        manifest.included_assets[0]
            .license
            .as_mut()
            .expect("sample has license")
            .commercial_use_allowed = Some(false);

        assert_eq!(
            manifest.effective_distribution_mode(),
            ExportDistributionMode::PublicCommercial
        );
        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::LicensePolicyBlocker {
                code: ExportLicensePolicyCode::CommercialUseNotAllowedForDistribution,
                ..
            })
        ));
    }

    #[test]
    fn validation_rejects_duplicate_included_asset_ids() {
        let mut manifest = sample_export_manifest();
        manifest.included_assets[1].asset_id = manifest.included_assets[0].asset_id.clone();

        assert!(matches!(
            manifest.validate(),
            Err(ExportManifestValidationError::DuplicateIncludedAssetId { .. })
        ));
    }

    #[test]
    fn missing_content_hashes_default_to_empty_list() {
        let json = r#"{
          "schemaVersion": 0,
          "engineVersion": "0.1.0",
          "buildProfile": "development",
          "project": {
            "id": "starter-village",
            "name": "Starter Village",
            "gameTypeTargets": ["topDown"]
          },
          "entry": {
            "sceneId": "scene.village-preview",
            "mapId": "map.village"
          },
          "contentRoot": "content",
          "assetBundles": [
            {
              "id": "asset-registry",
              "kind": "assetRegistry",
              "path": "asset-registry.json"
            }
          ],
          "saveNamespace": "starter-village",
          "featureFlags": {
            "menus": true,
            "saves": true,
            "lighting": true,
            "particles": true,
            "onlineServices": false
          }
        }"#;
        let manifest: ExportManifest =
            serde_json::from_str(json).expect("manifest should deserialize");

        manifest
            .validate()
            .expect("manifest without content hashes should validate");
        assert!(manifest.content_hashes.is_empty());
        assert_eq!(
            manifest.effective_distribution_mode(),
            ExportDistributionMode::PrivatePlaytest
        );
        assert_eq!(manifest.license_outputs.licenses_path, "LICENSES.txt");
        assert!(manifest.included_assets.is_empty());
    }

    #[test]
    fn export_manifest_schema_is_valid_json_document() {
        let schema: Value = serde_json::from_str(include_str!(
            "../../../schemas/tiles-export-manifest.schema.json"
        ))
        .expect("export manifest schema should parse");

        assert_eq!(
            schema["$id"],
            "https://tiles-engine.dev/schemas/tiles-export-manifest.schema.json"
        );
    }
}
