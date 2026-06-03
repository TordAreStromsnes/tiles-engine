use std::{
    collections::HashSet,
    env,
    error::Error,
    fmt, fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

pub const PROJECT_HISTORY_SCHEMA_VERSION: u32 = 0;
pub const PROJECT_HISTORY_DOCUMENT_FILE_NAME: &str = "project-history.json";
pub const PROJECT_HISTORY_HOURLY_SNAPSHOT_TAG: &str = "hourlySnapshot";
pub const PROJECT_HISTORY_DAILY_SNAPSHOT_TAG: &str = "dailySnapshot";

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHistoryStorageAdapter {
    root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHistoryAppendRequest {
    pub engine_version: String,
    pub project_id: String,
    pub project_content_hash: String,
    pub retention: ProjectHistoryRetentionPolicy,
    pub entry: ProjectHistoryEntry,
    pub artifacts: Vec<ProjectHistoryArtifactWrite>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectHistoryArtifactWrite {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug)]
pub enum ProjectHistoryStorageError {
    InvalidPathSegment {
        field: &'static str,
        value: String,
    },
    UserCacheRootUnavailable {
        platform: crate::RuntimeSavePlatform,
        reason: String,
    },
    ProjectIdMismatch {
        expected: String,
        actual: String,
    },
    DocumentRead {
        path: PathBuf,
        source: io::Error,
    },
    DocumentJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    DocumentInvalid {
        path: PathBuf,
        reason: String,
    },
    DocumentWrite {
        path: PathBuf,
        reason: String,
    },
    DirectoryCreate {
        path: PathBuf,
        source: io::Error,
    },
    DirectoryRead {
        path: PathBuf,
        source: io::Error,
    },
    ArtifactWrite {
        path: PathBuf,
        source: io::Error,
    },
    ArtifactRemove {
        path: PathBuf,
        source: io::Error,
    },
    InvalidArtifactPath {
        path: String,
    },
}

impl fmt::Display for ProjectHistoryStorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPathSegment { field, value } => write!(
                formatter,
                "{field} `{value}` is not safe to use as a project history path segment"
            ),
            Self::UserCacheRootUnavailable { platform, reason } => write!(
                formatter,
                "could not resolve user cache root for {platform:?}: {reason}"
            ),
            Self::ProjectIdMismatch { expected, actual } => write!(
                formatter,
                "project history for `{expected}` cannot accept entry for `{actual}`"
            ),
            Self::DocumentRead { path, source } => write!(
                formatter,
                "failed to read project history document {}: {source}",
                path.display()
            ),
            Self::DocumentJson { path, source } => write!(
                formatter,
                "failed to parse project history document {}: {source}",
                path.display()
            ),
            Self::DocumentInvalid { path, reason } => write!(
                formatter,
                "project history document {} is invalid: {reason}",
                path.display()
            ),
            Self::DocumentWrite { path, reason } => write!(
                formatter,
                "failed to write project history document {}: {reason}",
                path.display()
            ),
            Self::DirectoryCreate { path, source } => write!(
                formatter,
                "failed to create project history directory {}: {source}",
                path.display()
            ),
            Self::DirectoryRead { path, source } => write!(
                formatter,
                "failed to read project history directory {}: {source}",
                path.display()
            ),
            Self::ArtifactWrite { path, source } => write!(
                formatter,
                "failed to write project history artifact {}: {source}",
                path.display()
            ),
            Self::ArtifactRemove { path, source } => write!(
                formatter,
                "failed to remove project history artifact {}: {source}",
                path.display()
            ),
            Self::InvalidArtifactPath { path } => {
                write!(
                    formatter,
                    "project history artifact path `{path}` is invalid"
                )
            }
        }
    }
}

impl Error for ProjectHistoryStorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::DocumentRead { source, .. }
            | Self::DirectoryCreate { source, .. }
            | Self::DirectoryRead { source, .. }
            | Self::ArtifactWrite { source, .. }
            | Self::ArtifactRemove { source, .. } => Some(source),
            Self::DocumentJson { source, .. } => Some(source),
            Self::InvalidPathSegment { .. }
            | Self::UserCacheRootUnavailable { .. }
            | Self::ProjectIdMismatch { .. }
            | Self::DocumentInvalid { .. }
            | Self::DocumentWrite { .. }
            | Self::InvalidArtifactPath { .. } => None,
        }
    }
}

impl ProjectHistoryStorageAdapter {
    pub fn local_app_managed(project_id: &str) -> Result<Self, ProjectHistoryStorageError> {
        let platform = crate::RuntimeSavePlatform::current();
        let user_cache_root = current_user_cache_root(platform)?;

        Self::local_app_managed_for_platform(platform, user_cache_root, project_id)
    }

    pub fn local_app_managed_for_platform(
        platform: crate::RuntimeSavePlatform,
        user_cache_root: impl AsRef<Path>,
        project_id: &str,
    ) -> Result<Self, ProjectHistoryStorageError> {
        validate_path_segment("projectId", project_id)?;

        let user_cache_root = user_cache_root.as_ref();
        let app_root = match platform {
            crate::RuntimeSavePlatform::Windows | crate::RuntimeSavePlatform::MacOs => {
                user_cache_root.join("Tiles Engine")
            }
            crate::RuntimeSavePlatform::Linux => user_cache_root.join("tiles-engine"),
        };

        Ok(Self {
            root: app_root.join("project-history").join(project_id),
        })
    }

    pub fn for_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn document_path(&self) -> PathBuf {
        self.root.join(PROJECT_HISTORY_DOCUMENT_FILE_NAME)
    }

    pub fn read_document(
        &self,
    ) -> Result<Option<ProjectHistoryDocument>, ProjectHistoryStorageError> {
        read_project_history_document(&self.document_path())
    }

    pub fn append_entry(
        &self,
        request: ProjectHistoryAppendRequest,
    ) -> Result<ProjectHistoryDocument, ProjectHistoryStorageError> {
        append_project_history_entry(&self.root, request)
    }
}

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

pub fn append_project_history_entry(
    history_root: impl AsRef<Path>,
    request: ProjectHistoryAppendRequest,
) -> Result<ProjectHistoryDocument, ProjectHistoryStorageError> {
    let history_root = history_root.as_ref();
    fs::create_dir_all(history_root).map_err(|source| {
        ProjectHistoryStorageError::DirectoryCreate {
            path: history_root.to_path_buf(),
            source,
        }
    })?;

    for artifact in &request.artifacts {
        write_history_artifact(history_root, artifact)?;
    }

    let document_path = history_root.join(PROJECT_HISTORY_DOCUMENT_FILE_NAME);
    let mut document =
        read_project_history_document(&document_path)?.unwrap_or_else(|| ProjectHistoryDocument {
            schema_version: PROJECT_HISTORY_SCHEMA_VERSION,
            engine_version: request.engine_version.clone(),
            project_id: request.project_id.clone(),
            project_content_hash: request.project_content_hash.clone(),
            storage_profile: ProjectHistoryStorageProfile::LocalAppManaged,
            created_at_utc: request.entry.created_at_utc.clone(),
            updated_at_utc: request.entry.created_at_utc.clone(),
            retention: request.retention.clone(),
            entries: Vec::new(),
        });

    if document.project_id != request.project_id {
        return Err(ProjectHistoryStorageError::ProjectIdMismatch {
            expected: document.project_id,
            actual: request.project_id,
        });
    }

    document.engine_version = request.engine_version;
    document.project_content_hash = request.project_content_hash;
    document.updated_at_utc = request.entry.created_at_utc.clone();
    document.retention = request.retention;
    document.entries.push(request.entry);

    apply_project_history_retention(history_root, &mut document)?;
    write_project_history_document(&document_path, &document)?;

    Ok(document)
}

pub fn read_project_history_document(
    document_path: impl AsRef<Path>,
) -> Result<Option<ProjectHistoryDocument>, ProjectHistoryStorageError> {
    let document_path = document_path.as_ref();
    if !document_path.is_file() {
        return Ok(None);
    }

    let bytes =
        fs::read(document_path).map_err(|source| ProjectHistoryStorageError::DocumentRead {
            path: document_path.to_path_buf(),
            source,
        })?;
    let document: ProjectHistoryDocument = serde_json::from_slice(&bytes).map_err(|source| {
        ProjectHistoryStorageError::DocumentJson {
            path: document_path.to_path_buf(),
            source,
        }
    })?;

    document
        .validate()
        .map_err(|error| ProjectHistoryStorageError::DocumentInvalid {
            path: document_path.to_path_buf(),
            reason: error.to_string(),
        })?;

    Ok(Some(document))
}

pub fn project_history_content_hash(bytes: &[u8]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }

    format!("fnv1a64:{hash:016x}")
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

fn write_project_history_document(
    document_path: &Path,
    document: &ProjectHistoryDocument,
) -> Result<(), ProjectHistoryStorageError> {
    document
        .validate()
        .map_err(|error| ProjectHistoryStorageError::DocumentInvalid {
            path: document_path.to_path_buf(),
            reason: error.to_string(),
        })?;

    let parent = document_path
        .parent()
        .expect("project history document path should have a parent");
    fs::create_dir_all(parent).map_err(|source| ProjectHistoryStorageError::DirectoryCreate {
        path: parent.to_path_buf(),
        source,
    })?;

    let json = serde_json::to_vec_pretty(document).map_err(|error| {
        ProjectHistoryStorageError::DocumentWrite {
            path: document_path.to_path_buf(),
            reason: error.to_string(),
        }
    })?;
    fs::write(document_path, json).map_err(|error| ProjectHistoryStorageError::DocumentWrite {
        path: document_path.to_path_buf(),
        reason: error.to_string(),
    })
}

fn write_history_artifact(
    history_root: &Path,
    artifact: &ProjectHistoryArtifactWrite,
) -> Result<(), ProjectHistoryStorageError> {
    if !is_relative_history_path(&artifact.path) {
        return Err(ProjectHistoryStorageError::InvalidArtifactPath {
            path: artifact.path.clone(),
        });
    }

    let path = history_root.join(&artifact.path);
    let parent = path
        .parent()
        .expect("history artifact path should have a parent");
    fs::create_dir_all(parent).map_err(|source| ProjectHistoryStorageError::DirectoryCreate {
        path: parent.to_path_buf(),
        source,
    })?;
    fs::write(&path, &artifact.bytes)
        .map_err(|source| ProjectHistoryStorageError::ArtifactWrite { path, source })
}

fn apply_project_history_retention(
    history_root: &Path,
    document: &mut ProjectHistoryDocument,
) -> Result<(), ProjectHistoryStorageError> {
    let keep_last_start = document
        .entries
        .len()
        .saturating_sub(document.retention.keep_last_actions as usize);

    for (index, entry) in document.entries.iter_mut().enumerate() {
        if should_keep_history_entry(index, keep_last_start, entry) {
            continue;
        }

        prune_entry_artifacts(history_root, entry)?;
    }

    apply_project_history_storage_cap(history_root, document, keep_last_start)?;

    Ok(())
}

fn apply_project_history_storage_cap(
    history_root: &Path,
    document: &mut ProjectHistoryDocument,
    keep_last_start: usize,
) -> Result<(), ProjectHistoryStorageError> {
    let max_bytes = u64::from(document.retention.max_storage_megabytes) * 1024 * 1024;
    if history_storage_size_bytes(history_root)? <= max_bytes {
        return Ok(());
    }

    for (index, entry) in document.entries.iter_mut().enumerate() {
        if index >= keep_last_start || entry.storage.status == ProjectHistoryStorageStatus::Pruned {
            continue;
        }

        prune_entry_artifacts(history_root, entry)?;

        if history_storage_size_bytes(history_root)? <= max_bytes {
            break;
        }
    }

    Ok(())
}

fn should_keep_history_entry(
    index: usize,
    keep_last_start: usize,
    entry: &ProjectHistoryEntry,
) -> bool {
    index >= keep_last_start
        || entry
            .tags
            .iter()
            .any(|tag| tag == PROJECT_HISTORY_HOURLY_SNAPSHOT_TAG)
        || entry
            .tags
            .iter()
            .any(|tag| tag == PROJECT_HISTORY_DAILY_SNAPSHOT_TAG)
}

fn prune_entry_artifacts(
    history_root: &Path,
    entry: &mut ProjectHistoryEntry,
) -> Result<(), ProjectHistoryStorageError> {
    if entry.storage.status == ProjectHistoryStorageStatus::Pruned {
        return Ok(());
    }

    let paths = entry_artifact_paths(entry);
    for path in paths {
        remove_history_artifact(history_root, &path)?;
    }

    entry.storage.status = ProjectHistoryStorageStatus::Pruned;
    Ok(())
}

fn entry_artifact_paths(entry: &ProjectHistoryEntry) -> Vec<String> {
    let mut paths = Vec::new();

    if let Some(path) = &entry.storage.snapshot_path {
        paths.push(path.clone());
    }
    if let Some(path) = &entry.storage.delta_path {
        paths.push(path.clone());
    }
    for file in &entry.changed_files {
        if let Some(path) = &file.before_storage_path {
            paths.push(path.clone());
        }
        if let Some(path) = &file.after_storage_path {
            paths.push(path.clone());
        }
        if let Some(path) = &file.diff_path {
            paths.push(path.clone());
        }
    }

    paths.sort();
    paths.dedup();
    paths
}

fn remove_history_artifact(
    history_root: &Path,
    relative_path: &str,
) -> Result<(), ProjectHistoryStorageError> {
    if !is_relative_history_path(relative_path) {
        return Err(ProjectHistoryStorageError::InvalidArtifactPath {
            path: relative_path.to_string(),
        });
    }

    let path = history_root.join(relative_path);
    if !path.exists() {
        return Ok(());
    }

    if path.is_dir() {
        fs::remove_dir_all(&path)
    } else {
        fs::remove_file(&path)
    }
    .map_err(|source| ProjectHistoryStorageError::ArtifactRemove { path, source })
}

fn history_storage_size_bytes(path: &Path) -> Result<u64, ProjectHistoryStorageError> {
    if !path.exists() {
        return Ok(0);
    }

    let metadata =
        fs::metadata(path).map_err(|source| ProjectHistoryStorageError::DirectoryRead {
            path: path.to_path_buf(),
            source,
        })?;

    if metadata.is_file() {
        return Ok(metadata.len());
    }

    let mut total = 0;
    for entry in fs::read_dir(path).map_err(|source| ProjectHistoryStorageError::DirectoryRead {
        path: path.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| ProjectHistoryStorageError::DirectoryRead {
            path: path.to_path_buf(),
            source,
        })?;
        total += history_storage_size_bytes(&entry.path())?;
    }

    Ok(total)
}

fn current_user_cache_root(
    platform: crate::RuntimeSavePlatform,
) -> Result<PathBuf, ProjectHistoryStorageError> {
    match platform {
        crate::RuntimeSavePlatform::Windows => env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| {
                env::var_os("USERPROFILE")
                    .map(PathBuf::from)
                    .map(|home| home.join("AppData").join("Local"))
            })
            .ok_or_else(|| ProjectHistoryStorageError::UserCacheRootUnavailable {
                platform,
                reason: "LOCALAPPDATA and USERPROFILE are not set".to_string(),
            }),
        crate::RuntimeSavePlatform::MacOs => env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join("Library").join("Caches"))
            .ok_or_else(|| ProjectHistoryStorageError::UserCacheRootUnavailable {
                platform,
                reason: "HOME is not set".to_string(),
            }),
        crate::RuntimeSavePlatform::Linux => env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".cache"))
            })
            .ok_or_else(|| ProjectHistoryStorageError::UserCacheRootUnavailable {
                platform,
                reason: "XDG_CACHE_HOME and HOME are not set".to_string(),
            }),
    }
}

fn validate_path_segment(
    field: &'static str,
    value: &str,
) -> Result<(), ProjectHistoryStorageError> {
    if value.trim().is_empty()
        || value.trim() != value
        || value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
        || value
            .chars()
            .any(|character| matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        || value.chars().any(char::is_control)
    {
        return Err(ProjectHistoryStorageError::InvalidPathSegment {
            field,
            value: value.to_string(),
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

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
    fn sample_project_history_represents_local_hybrid_retention_contract() {
        let history = sample_project_history_document();

        assert_eq!(
            history.storage_profile,
            ProjectHistoryStorageProfile::LocalAppManaged
        );
        assert!(history.retention.keep_last_actions > 0);
        assert!(history.retention.keep_hourly_snapshots_for_hours > 0);
        assert!(history.retention.keep_daily_snapshots_for_days > 0);
        assert!(history.retention.max_storage_megabytes > 0);
        assert!(history.entries.iter().any(|entry| {
            entry.storage.kind == ProjectHistoryEntryStorageKind::FullSnapshot
                && entry.storage.snapshot_path.is_some()
        }));
        assert!(history.entries.iter().any(|entry| {
            entry.storage.kind == ProjectHistoryEntryStorageKind::Delta
                && entry.storage.delta_path.is_some()
                && !entry.changed_files.is_empty()
        }));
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

    #[test]
    fn local_app_managed_storage_uses_project_scoped_cache_root() {
        let adapter = ProjectHistoryStorageAdapter::local_app_managed_for_platform(
            crate::RuntimeSavePlatform::Windows,
            Path::new("AppData/Local"),
            "starter-village",
        )
        .expect("history adapter should resolve");

        assert_eq!(
            adapter.root(),
            Path::new("AppData/Local")
                .join("Tiles Engine")
                .join("project-history")
                .join("starter-village")
        );
    }

    #[test]
    fn storage_adapter_appends_history_without_project_local_files() {
        let project_root = temp_history_root("history-project-root");
        let history_root = temp_history_root("history-storage-root");
        let adapter = ProjectHistoryStorageAdapter::for_root(&history_root);
        let sample = sample_project_history_document();
        let entry = sample.entries[0].clone();
        let snapshot_path = entry.storage.snapshot_path.clone().expect("snapshot path");

        let document = adapter
            .append_entry(ProjectHistoryAppendRequest {
                engine_version: sample.engine_version.clone(),
                project_id: sample.project_id.clone(),
                project_content_hash: entry.project_content_hash_after.clone(),
                retention: sample.retention.clone(),
                artifacts: vec![ProjectHistoryArtifactWrite {
                    path: snapshot_path.clone(),
                    bytes: b"full snapshot".to_vec(),
                }],
                entry,
            })
            .expect("history entry should append");
        let json = fs::read_to_string(adapter.document_path()).expect("history should read");

        assert_eq!(document.entries.len(), 1);
        assert!(history_root.join(snapshot_path).is_file());
        assert!(!project_root
            .join(PROJECT_HISTORY_DOCUMENT_FILE_NAME)
            .exists());
        assert!(!json.contains(&project_root.display().to_string()));

        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&history_root);
    }

    #[test]
    fn retention_prunes_old_artifacts_but_keeps_metadata() {
        let history_root = temp_history_root("history-retention");
        let adapter = ProjectHistoryStorageAdapter::for_root(&history_root);
        let mut sample = sample_project_history_document();
        sample.retention.keep_last_actions = 1;
        let first = sample.entries[0].clone();
        let second = sample.entries[1].clone();
        let first_path = first.storage.snapshot_path.clone().expect("snapshot path");
        let second_path = second.storage.delta_path.clone().expect("delta path");

        adapter
            .append_entry(ProjectHistoryAppendRequest {
                engine_version: sample.engine_version.clone(),
                project_id: sample.project_id.clone(),
                project_content_hash: first.project_content_hash_after.clone(),
                retention: sample.retention.clone(),
                artifacts: vec![ProjectHistoryArtifactWrite {
                    path: first_path.clone(),
                    bytes: b"old snapshot".to_vec(),
                }],
                entry: first,
            })
            .expect("first entry should append");

        let document = adapter
            .append_entry(ProjectHistoryAppendRequest {
                engine_version: sample.engine_version.clone(),
                project_id: sample.project_id.clone(),
                project_content_hash: second.project_content_hash_after.clone(),
                retention: sample.retention,
                artifacts: vec![ProjectHistoryArtifactWrite {
                    path: second_path.clone(),
                    bytes: b"new delta".to_vec(),
                }],
                entry: second,
            })
            .expect("second entry should append");

        assert_eq!(document.entries.len(), 2);
        assert_eq!(
            document.entries[0].storage.status,
            ProjectHistoryStorageStatus::Pruned
        );
        assert_eq!(
            document.entries[1].storage.status,
            ProjectHistoryStorageStatus::Retained
        );
        assert!(!history_root.join(first_path).exists());
        assert!(history_root.join(second_path).is_file());

        let _ = fs::remove_dir_all(&history_root);
    }

    #[test]
    fn retention_storage_cap_can_prune_old_snapshot_exceptions() {
        let history_root = temp_history_root("history-retention-cap");
        let adapter = ProjectHistoryStorageAdapter::for_root(&history_root);
        let mut sample = sample_project_history_document();
        sample.retention.keep_last_actions = 1;
        sample.retention.max_storage_megabytes = 1;
        let mut first = sample.entries[0].clone();
        first
            .tags
            .push(PROJECT_HISTORY_HOURLY_SNAPSHOT_TAG.to_string());
        let second = sample.entries[1].clone();
        let first_path = first.storage.snapshot_path.clone().expect("snapshot path");
        let second_path = second.storage.delta_path.clone().expect("delta path");

        adapter
            .append_entry(ProjectHistoryAppendRequest {
                engine_version: sample.engine_version.clone(),
                project_id: sample.project_id.clone(),
                project_content_hash: first.project_content_hash_after.clone(),
                retention: sample.retention.clone(),
                artifacts: vec![ProjectHistoryArtifactWrite {
                    path: first_path.clone(),
                    bytes: vec![1; 2 * 1024 * 1024],
                }],
                entry: first,
            })
            .expect("first entry should append");

        let document = adapter
            .append_entry(ProjectHistoryAppendRequest {
                engine_version: sample.engine_version.clone(),
                project_id: sample.project_id.clone(),
                project_content_hash: second.project_content_hash_after.clone(),
                retention: sample.retention,
                artifacts: vec![ProjectHistoryArtifactWrite {
                    path: second_path.clone(),
                    bytes: b"new delta".to_vec(),
                }],
                entry: second,
            })
            .expect("second entry should append");

        assert_eq!(
            document.entries[0].storage.status,
            ProjectHistoryStorageStatus::Pruned
        );
        assert_eq!(
            document.entries[1].storage.status,
            ProjectHistoryStorageStatus::Retained
        );
        assert!(!history_root.join(first_path).exists());
        assert!(history_root.join(second_path).is_file());

        let _ = fs::remove_dir_all(&history_root);
    }

    fn temp_history_root(name: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();

        env::temp_dir().join(format!(
            "tiles-engine-{name}-{}-{timestamp}",
            std::process::id()
        ))
    }
}
