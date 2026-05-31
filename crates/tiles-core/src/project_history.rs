use std::{collections::HashSet, error::Error, fmt};

use serde::{Deserialize, Serialize};

pub const PROJECT_HISTORY_SCHEMA_VERSION: u32 = 0;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHistoryDocument {
    pub schema_version: u32,
    pub engine_version: String,
    pub project_id: String,
    pub project_content_hash: String,
    pub storage_profile: ProjectHistoryStorageProfile,
    pub created_at_utc: String,
    pub updated_at_utc: String,
    pub retention: ProjectHistoryRetentionPolicy,
    pub entries: Vec<ProjectHistoryEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryStorageProfile {
    LocalAppManaged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHistoryRetentionPolicy {
    pub keep_last_actions: u32,
    pub keep_hourly_snapshots_for_hours: u32,
    pub keep_daily_snapshots_for_days: u32,
    pub max_storage_megabytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHistoryEntry {
    pub id: String,
    pub created_at_utc: String,
    pub summary: String,
    pub author: ProjectHistoryAuthor,
    pub action_kind: ProjectHistoryActionKind,
    pub project_content_hash_before: String,
    pub project_content_hash_after: String,
    pub storage: ProjectHistoryEntryStorage,
    pub changed_files: Vec<ProjectHistoryChangedFile>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHistoryAuthor {
    pub kind: ProjectHistoryAuthorKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryAuthorKind {
    User,
    System,
    Generator,
    Importer,
    Assistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryActionKind {
    ProjectCreated,
    ManualCheckpoint,
    AssetEdited,
    MapEdited,
    SceneEdited,
    GeneratorRun,
    Import,
    Export,
    SettingsChanged,
    BulkOperation,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHistoryEntryStorage {
    pub kind: ProjectHistoryEntryStorageKind,
    pub status: ProjectHistoryStorageStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryEntryStorageKind {
    FullSnapshot,
    ChangedFiles,
    Delta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryStorageStatus {
    Retained,
    Pruned,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHistoryChangedFile {
    pub path: String,
    pub change_kind: ProjectHistoryFileChangeKind,
    pub content_kind: ProjectHistoryFileContentKind,
    pub storage_strategy: ProjectHistoryFileStorageStrategy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_storage_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_storage_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryFileChangeKind {
    Added,
    Modified,
    Deleted,
    Moved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryFileContentKind {
    Json,
    Text,
    Png,
    Binary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectHistoryFileStorageStrategy {
    SnapshotCopy,
    TextDiff,
    StructuredDelta,
    BinaryCopy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectHistoryValidationError {
    UnsupportedSchemaVersion {
        actual: u32,
    },
    EmptyField {
        field: String,
    },
    InvalidRetention {
        field: &'static str,
    },
    DuplicateEntryId {
        id: String,
    },
    DuplicateTag {
        tag: String,
    },
    InvalidRelativePath {
        field: String,
        path: String,
    },
    MissingStoragePath {
        entry_id: String,
        kind: ProjectHistoryEntryStorageKind,
    },
    MissingChangedFiles {
        entry_id: String,
        kind: ProjectHistoryEntryStorageKind,
    },
    MissingHash {
        file_path: String,
        field: &'static str,
    },
    MissingPreviousPath {
        file_path: String,
    },
    InvalidBinaryDiff {
        file_path: String,
    },
}

impl fmt::Display for ProjectHistoryValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion { actual } => write!(
                formatter,
                "unsupported project history schema version {actual}; expected {PROJECT_HISTORY_SCHEMA_VERSION}"
            ),
            Self::EmptyField { field } => {
                write!(formatter, "project history field `{field}` must not be empty")
            }
            Self::InvalidRetention { field } => write!(
                formatter,
                "project history retention field `{field}` must be greater than zero"
            ),
            Self::DuplicateEntryId { id } => {
                write!(formatter, "duplicate project history entry id `{id}`")
            }
            Self::DuplicateTag { tag } => {
                write!(formatter, "duplicate project history tag `{tag}`")
            }
            Self::InvalidRelativePath { field, path } => write!(
                formatter,
                "project history path `{path}` in `{field}` must be relative and stay inside history storage"
            ),
            Self::MissingStoragePath { entry_id, kind } => write!(
                formatter,
                "project history entry `{entry_id}` with storage kind `{kind:?}` is missing a required storage path"
            ),
            Self::MissingChangedFiles { entry_id, kind } => write!(
                formatter,
                "project history entry `{entry_id}` with storage kind `{kind:?}` needs changed files"
            ),
            Self::MissingHash { file_path, field } => write!(
                formatter,
                "project history changed file `{file_path}` is missing `{field}`"
            ),
            Self::MissingPreviousPath { file_path } => write!(
                formatter,
                "project history moved file `{file_path}` needs `previousPath`"
            ),
            Self::InvalidBinaryDiff { file_path } => write!(
                formatter,
                "project history binary or PNG file `{file_path}` must be stored as a copy, not a text diff"
            ),
        }
    }
}

impl Error for ProjectHistoryValidationError {}

impl ProjectHistoryDocument {
    pub fn validate(&self) -> Result<(), ProjectHistoryValidationError> {
        if self.schema_version != PROJECT_HISTORY_SCHEMA_VERSION {
            return Err(ProjectHistoryValidationError::UnsupportedSchemaVersion {
                actual: self.schema_version,
            });
        }

        require_non_empty("engineVersion", &self.engine_version)?;
        require_non_empty("projectId", &self.project_id)?;
        require_non_empty("projectContentHash", &self.project_content_hash)?;
        require_non_empty("createdAtUtc", &self.created_at_utc)?;
        require_non_empty("updatedAtUtc", &self.updated_at_utc)?;
        self.retention.validate()?;
        validate_entries(&self.entries)
    }
}

impl ProjectHistoryRetentionPolicy {
    fn validate(&self) -> Result<(), ProjectHistoryValidationError> {
        validate_retention_count("keepLastActions", self.keep_last_actions)?;
        validate_retention_count(
            "keepHourlySnapshotsForHours",
            self.keep_hourly_snapshots_for_hours,
        )?;
        validate_retention_count(
            "keepDailySnapshotsForDays",
            self.keep_daily_snapshots_for_days,
        )?;
        validate_retention_count("maxStorageMegabytes", self.max_storage_megabytes)
    }
}

impl ProjectHistoryEntry {
    fn validate(&self) -> Result<(), ProjectHistoryValidationError> {
        require_non_empty("entries[].id", &self.id)?;
        require_non_empty("entries[].createdAtUtc", &self.created_at_utc)?;
        require_non_empty("entries[].summary", &self.summary)?;
        require_non_empty(
            "entries[].projectContentHashBefore",
            &self.project_content_hash_before,
        )?;
        require_non_empty(
            "entries[].projectContentHashAfter",
            &self.project_content_hash_after,
        )?;
        self.author.validate()?;
        self.storage.validate(&self.id, &self.changed_files)?;
        validate_changed_files(&self.changed_files)?;
        validate_tags(&self.tags)
    }
}

impl ProjectHistoryAuthor {
    fn validate(&self) -> Result<(), ProjectHistoryValidationError> {
        validate_optional_non_empty("entries[].author.id", self.id.as_deref())?;
        validate_optional_non_empty("entries[].author.displayName", self.display_name.as_deref())?;

        if self.id.is_none() && self.display_name.is_none() {
            return Err(ProjectHistoryValidationError::EmptyField {
                field: "entries[].author.id|displayName".to_string(),
            });
        }

        Ok(())
    }
}

impl ProjectHistoryEntryStorage {
    fn validate(
        &self,
        entry_id: &str,
        changed_files: &[ProjectHistoryChangedFile],
    ) -> Result<(), ProjectHistoryValidationError> {
        validate_optional_history_path(
            "entries[].storage.snapshotPath",
            self.snapshot_path.as_deref(),
        )?;
        validate_optional_history_path("entries[].storage.deltaPath", self.delta_path.as_deref())?;

        if self.status == ProjectHistoryStorageStatus::Pruned {
            return Ok(());
        }

        match self.kind {
            ProjectHistoryEntryStorageKind::FullSnapshot => {
                if self.snapshot_path.is_none() {
                    return Err(ProjectHistoryValidationError::MissingStoragePath {
                        entry_id: entry_id.to_string(),
                        kind: self.kind,
                    });
                }
            }
            ProjectHistoryEntryStorageKind::ChangedFiles => {
                if changed_files.is_empty() {
                    return Err(ProjectHistoryValidationError::MissingChangedFiles {
                        entry_id: entry_id.to_string(),
                        kind: self.kind,
                    });
                }
            }
            ProjectHistoryEntryStorageKind::Delta => {
                if self.delta_path.is_none() {
                    return Err(ProjectHistoryValidationError::MissingStoragePath {
                        entry_id: entry_id.to_string(),
                        kind: self.kind,
                    });
                }
                if changed_files.is_empty() {
                    return Err(ProjectHistoryValidationError::MissingChangedFiles {
                        entry_id: entry_id.to_string(),
                        kind: self.kind,
                    });
                }
            }
        }

        Ok(())
    }
}

impl ProjectHistoryChangedFile {
    fn validate(&self) -> Result<(), ProjectHistoryValidationError> {
        validate_history_path("entries[].changedFiles[].path", &self.path)?;
        validate_optional_history_path(
            "entries[].changedFiles[].previousPath",
            self.previous_path.as_deref(),
        )?;
        validate_optional_non_empty(
            "entries[].changedFiles[].beforeHash",
            self.before_hash.as_deref(),
        )?;
        validate_optional_non_empty(
            "entries[].changedFiles[].afterHash",
            self.after_hash.as_deref(),
        )?;
        validate_optional_history_path(
            "entries[].changedFiles[].beforeStoragePath",
            self.before_storage_path.as_deref(),
        )?;
        validate_optional_history_path(
            "entries[].changedFiles[].afterStoragePath",
            self.after_storage_path.as_deref(),
        )?;
        validate_optional_history_path(
            "entries[].changedFiles[].diffPath",
            self.diff_path.as_deref(),
        )?;

        match self.change_kind {
            ProjectHistoryFileChangeKind::Added => {
                require_optional_hash(&self.path, "afterHash", self.after_hash.as_deref())?;
            }
            ProjectHistoryFileChangeKind::Modified => {
                require_optional_hash(&self.path, "beforeHash", self.before_hash.as_deref())?;
                require_optional_hash(&self.path, "afterHash", self.after_hash.as_deref())?;
            }
            ProjectHistoryFileChangeKind::Deleted => {
                require_optional_hash(&self.path, "beforeHash", self.before_hash.as_deref())?;
            }
            ProjectHistoryFileChangeKind::Moved => {
                require_optional_hash(&self.path, "beforeHash", self.before_hash.as_deref())?;
                require_optional_hash(&self.path, "afterHash", self.after_hash.as_deref())?;
                if self.previous_path.is_none() {
                    return Err(ProjectHistoryValidationError::MissingPreviousPath {
                        file_path: self.path.clone(),
                    });
                }
            }
        }

        if matches!(
            self.content_kind,
            ProjectHistoryFileContentKind::Png | ProjectHistoryFileContentKind::Binary
        ) && (self.storage_strategy == ProjectHistoryFileStorageStrategy::TextDiff
            || self.diff_path.is_some())
        {
            return Err(ProjectHistoryValidationError::InvalidBinaryDiff {
                file_path: self.path.clone(),
            });
        }

        Ok(())
    }
}

pub fn sample_project_history_document() -> ProjectHistoryDocument {
    ProjectHistoryDocument {
        schema_version: PROJECT_HISTORY_SCHEMA_VERSION,
        engine_version: env!("CARGO_PKG_VERSION").to_string(),
        project_id: "starter-village".to_string(),
        project_content_hash: "blake3:project-after-map-edit".to_string(),
        storage_profile: ProjectHistoryStorageProfile::LocalAppManaged,
        created_at_utc: "2026-05-28T10:00:00Z".to_string(),
        updated_at_utc: "2026-05-28T10:18:00Z".to_string(),
        retention: ProjectHistoryRetentionPolicy {
            keep_last_actions: 200,
            keep_hourly_snapshots_for_hours: 48,
            keep_daily_snapshots_for_days: 30,
            max_storage_megabytes: 2048,
        },
        entries: vec![
            ProjectHistoryEntry {
                id: "history.2026-05-28T10-00-00Z.project-created".to_string(),
                created_at_utc: "2026-05-28T10:00:00Z".to_string(),
                summary: "Created starter village project".to_string(),
                author: ProjectHistoryAuthor {
                    kind: ProjectHistoryAuthorKind::User,
                    id: Some("local-user".to_string()),
                    display_name: Some("Local Creator".to_string()),
                },
                action_kind: ProjectHistoryActionKind::ProjectCreated,
                project_content_hash_before: "blake3:empty-project".to_string(),
                project_content_hash_after: "blake3:project-created".to_string(),
                storage: ProjectHistoryEntryStorage {
                    kind: ProjectHistoryEntryStorageKind::FullSnapshot,
                    status: ProjectHistoryStorageStatus::Retained,
                    snapshot_path: Some("snapshots/2026-05-28T10-00-00Z.full.tar.zst".to_string()),
                    delta_path: None,
                },
                changed_files: vec![ProjectHistoryChangedFile {
                    path: "manifest.json".to_string(),
                    change_kind: ProjectHistoryFileChangeKind::Added,
                    content_kind: ProjectHistoryFileContentKind::Json,
                    storage_strategy: ProjectHistoryFileStorageStrategy::SnapshotCopy,
                    previous_path: None,
                    before_hash: None,
                    after_hash: Some("blake3:manifest-created".to_string()),
                    before_storage_path: None,
                    after_storage_path: Some(
                        "blobs/2026-05-28T10-00-00Z/manifest.json".to_string(),
                    ),
                    diff_path: None,
                }],
                tags: vec!["boundary".to_string(), "snapshot".to_string()],
            },
            ProjectHistoryEntry {
                id: "history.2026-05-28T10-18-00Z.paint-map-and-hero".to_string(),
                created_at_utc: "2026-05-28T10:18:00Z".to_string(),
                summary: "Painted village path and regenerated placeholder hero PNG".to_string(),
                author: ProjectHistoryAuthor {
                    kind: ProjectHistoryAuthorKind::Generator,
                    id: Some("tiles-engine.starter.generator".to_string()),
                    display_name: Some("Starter Generator".to_string()),
                },
                action_kind: ProjectHistoryActionKind::GeneratorRun,
                project_content_hash_before: "blake3:project-created".to_string(),
                project_content_hash_after: "blake3:project-after-map-edit".to_string(),
                storage: ProjectHistoryEntryStorage {
                    kind: ProjectHistoryEntryStorageKind::Delta,
                    status: ProjectHistoryStorageStatus::Retained,
                    snapshot_path: None,
                    delta_path: Some("deltas/2026-05-28T10-18-00Z.action.json".to_string()),
                },
                changed_files: vec![
                    ProjectHistoryChangedFile {
                        path: "maps/village.map.json".to_string(),
                        change_kind: ProjectHistoryFileChangeKind::Modified,
                        content_kind: ProjectHistoryFileContentKind::Json,
                        storage_strategy: ProjectHistoryFileStorageStrategy::StructuredDelta,
                        previous_path: None,
                        before_hash: Some("blake3:village-map-before".to_string()),
                        after_hash: Some("blake3:village-map-after".to_string()),
                        before_storage_path: None,
                        after_storage_path: None,
                        diff_path: Some(
                            "deltas/2026-05-28T10-18-00Z/village-map.patch".to_string(),
                        ),
                    },
                    ProjectHistoryChangedFile {
                        path: "assets/generated/placeholder-hero.png".to_string(),
                        change_kind: ProjectHistoryFileChangeKind::Added,
                        content_kind: ProjectHistoryFileContentKind::Png,
                        storage_strategy: ProjectHistoryFileStorageStrategy::SnapshotCopy,
                        previous_path: None,
                        before_hash: None,
                        after_hash: Some("blake3:placeholder-hero-png".to_string()),
                        before_storage_path: None,
                        after_storage_path: Some(
                            "blobs/2026-05-28T10-18-00Z/placeholder-hero.png".to_string(),
                        ),
                        diff_path: None,
                    },
                ],
                tags: vec!["generator".to_string(), "png-copy".to_string()],
            },
        ],
    }
}

fn validate_entries(entries: &[ProjectHistoryEntry]) -> Result<(), ProjectHistoryValidationError> {
    let mut seen_ids = HashSet::new();

    for entry in entries {
        entry.validate()?;
        if !seen_ids.insert(entry.id.as_str()) {
            return Err(ProjectHistoryValidationError::DuplicateEntryId {
                id: entry.id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_changed_files(
    files: &[ProjectHistoryChangedFile],
) -> Result<(), ProjectHistoryValidationError> {
    for file in files {
        file.validate()?;
    }

    Ok(())
}

fn validate_tags(tags: &[String]) -> Result<(), ProjectHistoryValidationError> {
    let mut seen = HashSet::new();

    for tag in tags {
        require_non_empty("entries[].tags[]", tag)?;
        if !seen.insert(tag.as_str()) {
            return Err(ProjectHistoryValidationError::DuplicateTag { tag: tag.clone() });
        }
    }

    Ok(())
}

fn validate_retention_count(
    field: &'static str,
    value: u32,
) -> Result<(), ProjectHistoryValidationError> {
    if value == 0 {
        Err(ProjectHistoryValidationError::InvalidRetention { field })
    } else {
        Ok(())
    }
}

fn require_non_empty(
    field: impl Into<String>,
    value: &str,
) -> Result<(), ProjectHistoryValidationError> {
    if value.trim().is_empty() {
        Err(ProjectHistoryValidationError::EmptyField {
            field: field.into(),
        })
    } else {
        Ok(())
    }
}

fn validate_optional_non_empty(
    field: &str,
    value: Option<&str>,
) -> Result<(), ProjectHistoryValidationError> {
    if value.is_some_and(|value| value.trim().is_empty()) {
        Err(ProjectHistoryValidationError::EmptyField {
            field: field.to_string(),
        })
    } else {
        Ok(())
    }
}

fn require_optional_hash(
    file_path: &str,
    field: &'static str,
    value: Option<&str>,
) -> Result<(), ProjectHistoryValidationError> {
    match value {
        Some(value) => require_non_empty(field, value),
        None => Err(ProjectHistoryValidationError::MissingHash {
            file_path: file_path.to_string(),
            field,
        }),
    }
}

fn validate_optional_history_path(
    field: &str,
    path: Option<&str>,
) -> Result<(), ProjectHistoryValidationError> {
    if let Some(path) = path {
        validate_history_path(field, path)?;
    }

    Ok(())
}

fn validate_history_path(field: &str, path: &str) -> Result<(), ProjectHistoryValidationError> {
    if !is_relative_history_path(path) {
        return Err(ProjectHistoryValidationError::InvalidRelativePath {
            field: field.to_string(),
            path: path.to_string(),
        });
    }

    Ok(())
}

fn is_relative_history_path(path: &str) -> bool {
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
    fn sample_project_history_validates() {
        let history = sample_project_history_document();

        history
            .validate()
            .expect("sample project history should validate");
        assert_eq!(history.schema_version, PROJECT_HISTORY_SCHEMA_VERSION);
        assert_eq!(
            history.storage_profile,
            ProjectHistoryStorageProfile::LocalAppManaged
        );
    }

    #[test]
    fn sample_project_history_round_trips_json() {
        let history = sample_project_history_document();
        let json = serde_json::to_string_pretty(&history).expect("history should serialize");
        let loaded: ProjectHistoryDocument =
            serde_json::from_str(&json).expect("history should deserialize");

        assert_eq!(loaded, history);
        loaded
            .validate()
            .expect("round-tripped project history should validate");
    }

    #[test]
    fn sample_project_history_file_validates() {
        let history: ProjectHistoryDocument = serde_json::from_str(include_str!(
            "../../../samples/history/starter.project-history.json"
        ))
        .expect("project history sample should deserialize");

        history
            .validate()
            .expect("project history sample should validate");
        assert_eq!(history.project_id, "starter-village");
    }

    #[test]
    fn project_history_schema_is_valid_json_document() {
        let schema: Value = serde_json::from_str(include_str!(
            "../../../schemas/tiles-project-history.schema.json"
        ))
        .expect("project history schema should parse");

        assert_eq!(
            schema["$id"],
            "https://tiles-engine.dev/schemas/tiles-project-history.schema.json"
        );
    }

    #[test]
    fn validation_rejects_absolute_or_parent_paths() {
        let mut history = sample_project_history_document();
        history.entries[0].storage.snapshot_path =
            Some("C:\\Users\\creator\\snapshot.tar.zst".to_string());

        assert!(matches!(
            history.validate(),
            Err(ProjectHistoryValidationError::InvalidRelativePath { .. })
        ));

        let mut history = sample_project_history_document();
        history.entries[1].changed_files[0].path = "../manifest.json".to_string();

        assert!(matches!(
            history.validate(),
            Err(ProjectHistoryValidationError::InvalidRelativePath { .. })
        ));
    }

    #[test]
    fn validation_rejects_duplicate_entry_ids() {
        let mut history = sample_project_history_document();
        history.entries[1].id = history.entries[0].id.clone();

        assert!(matches!(
            history.validate(),
            Err(ProjectHistoryValidationError::DuplicateEntryId { id })
                if id == "history.2026-05-28T10-00-00Z.project-created"
        ));
    }

    #[test]
    fn validation_rejects_zero_retention() {
        let mut history = sample_project_history_document();
        history.retention.keep_last_actions = 0;

        assert!(matches!(
            history.validate(),
            Err(ProjectHistoryValidationError::InvalidRetention {
                field: "keepLastActions"
            })
        ));
    }

    #[test]
    fn validation_rejects_text_diff_for_png_history() {
        let mut history = sample_project_history_document();
        let png_file = &mut history.entries[1].changed_files[1];
        png_file.storage_strategy = ProjectHistoryFileStorageStrategy::TextDiff;
        png_file.diff_path = Some("deltas/hero.patch".to_string());

        assert!(matches!(
            history.validate(),
            Err(ProjectHistoryValidationError::InvalidBinaryDiff { file_path })
                if file_path == "assets/generated/placeholder-hero.png"
        ));
    }
}
