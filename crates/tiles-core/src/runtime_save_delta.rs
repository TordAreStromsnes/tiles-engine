use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fmt,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{FacingDirection, ScenePosition};

pub const RUNTIME_SAVE_DELTA_SCHEMA_VERSION: u32 = 0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSaveDelta {
    pub save_schema_version: u32,
    pub save_id: String,
    pub engine_version: String,
    pub runtime_version: String,
    pub project_id: String,
    pub project_content_version: String,
    pub project_content_hash: String,
    pub created_at_utc: String,
    pub updated_at_utc: String,
    pub playtime_seconds: f32,
    pub content: RuntimeSaveContentManifest,
    pub migration: RuntimeSaveMigrationMetadata,
    pub deltas: RuntimeSaveDeltaSet,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSaveContentManifest {
    pub project_id: String,
    pub project_content_version: String,
    pub project_content_hash: String,
    pub maps: Vec<RuntimeSaveContentRef>,
    pub entities: Vec<RuntimeSaveContentRef>,
    pub assets: Vec<RuntimeSaveContentRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSaveContentRef {
    pub id: String,
    pub content_version: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSaveMigrationMetadata {
    pub status: RuntimeSaveMigrationStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_save_schema_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_save_schema_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migration_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeSaveMigrationStatus {
    Current,
    MigrationRequired,
    MigrationApplied,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSaveDeltaSet {
    pub player: RuntimePlayerDelta,
    pub maps: Vec<RuntimeMapDelta>,
    pub entities: Vec<RuntimeEntityDelta>,
    pub state_flags: Vec<RuntimeStateFlagDelta>,
    pub inventory: Vec<RuntimeInventoryDelta>,
    pub asset_instances: Vec<RuntimeAssetInstanceDelta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePlayerDelta {
    pub entity_id: String,
    pub current_map_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_id: Option<String>,
    pub position: ScenePosition,
    pub facing: FacingDirection,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeMapDelta {
    pub map_id: String,
    pub content_version: String,
    pub content_hash: String,
    pub layer_overrides: Vec<RuntimeLayerOverrideDelta>,
    pub door_states: Vec<RuntimeDoorStateDelta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeLayerOverrideDelta {
    pub layer_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDoorStateDelta {
    pub door_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    pub state_flags: Vec<RuntimeStateFlagDelta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeEntityDelta {
    pub entity_id: String,
    pub content_version: String,
    pub content_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<ScenePosition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facing: Option<FacingDirection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    pub component_states: Vec<RuntimeComponentStateDelta>,
    pub state_flags: Vec<RuntimeStateFlagDelta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeComponentStateDelta {
    pub component_id: String,
    pub component_kind: String,
    pub state: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStateFlagDelta {
    pub scope: String,
    pub key: String,
    pub value: RuntimeStateValue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum RuntimeStateValue {
    Bool(bool),
    Number(f32),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInventoryDelta {
    pub inventory_id: String,
    pub item_id: String,
    pub quantity_delta: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeAssetInstanceDelta {
    pub instance_id: String,
    pub asset_id: String,
    pub content_version: String,
    pub content_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    pub state_flags: Vec<RuntimeStateFlagDelta>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSaveContentMismatch {
    pub kind: RuntimeSaveContentKind,
    pub id: String,
    pub status: RuntimeSaveContentMismatchStatus,
    pub saved_content_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_content_version: Option<String>,
    pub saved_content_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_content_hash: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeSaveContentKind {
    Project,
    Map,
    Entity,
    Asset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeSaveContentMismatchStatus {
    ProjectIdMismatch,
    MissingCurrentContent,
    MismatchedVersion,
    MismatchedHash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeSaveDeltaValidationError {
    UnsupportedSaveSchemaVersion {
        actual: u32,
    },
    EmptyField {
        field: String,
    },
    InvalidPlaytime {
        save_id: String,
    },
    ContentManifestMismatch {
        field: &'static str,
    },
    DuplicateId {
        collection: &'static str,
        id: String,
    },
    EmptyDelta {
        collection: &'static str,
        id: String,
    },
    InvalidPosition {
        field: String,
    },
    InvalidOpacity {
        map_id: String,
        layer_id: String,
    },
    InvalidStateValue {
        field: String,
    },
    InvalidInventoryQuantity {
        inventory_id: String,
        item_id: String,
    },
    InvalidComponentState {
        entity_id: String,
        component_id: String,
    },
}

impl fmt::Display for RuntimeSaveDeltaValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSaveSchemaVersion { actual } => write!(
                formatter,
                "unsupported runtime save delta schema version {actual}; expected {RUNTIME_SAVE_DELTA_SCHEMA_VERSION}"
            ),
            Self::EmptyField { field } => write!(formatter, "runtime save delta field `{field}` must not be empty"),
            Self::InvalidPlaytime { save_id } => write!(
                formatter,
                "runtime save delta `{save_id}` playtime seconds must be finite and non-negative"
            ),
            Self::ContentManifestMismatch { field } => write!(
                formatter,
                "runtime save delta content manifest does not match root `{field}`"
            ),
            Self::DuplicateId { collection, id } => {
                write!(formatter, "duplicate runtime save delta {collection} id `{id}`")
            }
            Self::EmptyDelta { collection, id } => {
                write!(formatter, "runtime save delta {collection} `{id}` does not contain a change")
            }
            Self::InvalidPosition { field } => {
                write!(formatter, "runtime save delta position `{field}` is invalid")
            }
            Self::InvalidOpacity { map_id, layer_id } => write!(
                formatter,
                "runtime save delta map `{map_id}` layer `{layer_id}` opacity must be finite and between 0.0 and 1.0"
            ),
            Self::InvalidStateValue { field } => {
                write!(formatter, "runtime save delta state value `{field}` is invalid")
            }
            Self::InvalidInventoryQuantity {
                inventory_id,
                item_id,
            } => write!(
                formatter,
                "runtime save delta inventory `{inventory_id}` item `{item_id}` quantity delta must not be zero"
            ),
            Self::InvalidComponentState {
                entity_id,
                component_id,
            } => write!(
                formatter,
                "runtime save delta entity `{entity_id}` component `{component_id}` state must not be null"
            ),
        }
    }
}

impl Error for RuntimeSaveDeltaValidationError {}

impl RuntimeSaveDelta {
    pub fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        if self.save_schema_version != RUNTIME_SAVE_DELTA_SCHEMA_VERSION {
            return Err(
                RuntimeSaveDeltaValidationError::UnsupportedSaveSchemaVersion {
                    actual: self.save_schema_version,
                },
            );
        }

        require_non_empty("saveId", &self.save_id)?;
        require_non_empty("engineVersion", &self.engine_version)?;
        require_non_empty("runtimeVersion", &self.runtime_version)?;
        require_non_empty("projectId", &self.project_id)?;
        require_non_empty("projectContentVersion", &self.project_content_version)?;
        require_non_empty("projectContentHash", &self.project_content_hash)?;
        require_non_empty("createdAtUtc", &self.created_at_utc)?;
        require_non_empty("updatedAtUtc", &self.updated_at_utc)?;

        if !self.playtime_seconds.is_finite() || self.playtime_seconds < 0.0 {
            return Err(RuntimeSaveDeltaValidationError::InvalidPlaytime {
                save_id: self.save_id.clone(),
            });
        }

        self.content.validate()?;
        if self.content.project_id != self.project_id {
            return Err(RuntimeSaveDeltaValidationError::ContentManifestMismatch {
                field: "projectId",
            });
        }
        if self.content.project_content_version != self.project_content_version {
            return Err(RuntimeSaveDeltaValidationError::ContentManifestMismatch {
                field: "projectContentVersion",
            });
        }
        if self.content.project_content_hash != self.project_content_hash {
            return Err(RuntimeSaveDeltaValidationError::ContentManifestMismatch {
                field: "projectContentHash",
            });
        }

        self.migration.validate()?;
        self.deltas.validate()?;
        validate_tags("tags", &self.tags)
    }

    pub fn detect_content_mismatches(
        &self,
        current: &RuntimeSaveContentManifest,
    ) -> Vec<RuntimeSaveContentMismatch> {
        let mut mismatches = Vec::new();

        push_project_mismatch(self, current, &mut mismatches);
        push_ref_mismatches(
            RuntimeSaveContentKind::Map,
            &self.content.maps,
            &current.maps,
            &mut mismatches,
        );
        push_ref_mismatches(
            RuntimeSaveContentKind::Entity,
            &self.content.entities,
            &current.entities,
            &mut mismatches,
        );
        push_ref_mismatches(
            RuntimeSaveContentKind::Asset,
            &self.content.assets,
            &current.assets,
            &mut mismatches,
        );

        mismatches
    }
}

impl RuntimeSaveContentManifest {
    pub fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("content.projectId", &self.project_id)?;
        require_non_empty(
            "content.projectContentVersion",
            &self.project_content_version,
        )?;
        require_non_empty("content.projectContentHash", &self.project_content_hash)?;
        validate_content_refs("maps", &self.maps)?;
        validate_content_refs("entities", &self.entities)?;
        validate_content_refs("assets", &self.assets)
    }
}

impl RuntimeSaveMigrationMetadata {
    pub fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        if self
            .migration_id
            .as_ref()
            .is_some_and(|migration_id| migration_id.trim().is_empty())
        {
            return Err(RuntimeSaveDeltaValidationError::EmptyField {
                field: "migration.migrationId".to_string(),
            });
        }

        if self.status == RuntimeSaveMigrationStatus::MigrationApplied
            && self.migration_id.is_none()
        {
            return Err(RuntimeSaveDeltaValidationError::EmptyField {
                field: "migration.migrationId".to_string(),
            });
        }

        validate_tags("migration.notes", &self.notes)
    }
}

impl RuntimeSaveDeltaSet {
    pub fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        self.player.validate()?;
        validate_map_deltas(&self.maps)?;
        validate_entity_deltas(&self.entities)?;
        validate_state_flags("deltas.stateFlags", &self.state_flags)?;
        validate_inventory_deltas(&self.inventory)?;
        validate_asset_instance_deltas(&self.asset_instances)
    }
}

impl RuntimePlayerDelta {
    fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.player.entityId", &self.entity_id)?;
        require_non_empty("deltas.player.currentMapId", &self.current_map_id)?;
        validate_optional_non_empty("deltas.player.spawnId", self.spawn_id.as_deref())?;
        validate_position("deltas.player.position", self.position)
    }
}

impl RuntimeMapDelta {
    fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.maps.mapId", &self.map_id)?;
        require_non_empty("deltas.maps.contentVersion", &self.content_version)?;
        require_non_empty("deltas.maps.contentHash", &self.content_hash)?;

        if self.layer_overrides.is_empty() && self.door_states.is_empty() {
            return Err(RuntimeSaveDeltaValidationError::EmptyDelta {
                collection: "map",
                id: self.map_id.clone(),
            });
        }

        validate_layer_overrides(&self.map_id, &self.layer_overrides)?;
        validate_door_states(&self.map_id, &self.door_states)
    }
}

impl RuntimeLayerOverrideDelta {
    fn validate(&self, map_id: &str) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.maps.layerOverrides.layerId", &self.layer_id)?;

        if self.visible.is_none() && self.opacity.is_none() {
            return Err(RuntimeSaveDeltaValidationError::EmptyDelta {
                collection: "layer",
                id: self.layer_id.clone(),
            });
        }

        if self
            .opacity
            .is_some_and(|opacity| !opacity.is_finite() || !(0.0..=1.0).contains(&opacity))
        {
            return Err(RuntimeSaveDeltaValidationError::InvalidOpacity {
                map_id: map_id.to_string(),
                layer_id: self.layer_id.clone(),
            });
        }

        Ok(())
    }
}

impl RuntimeDoorStateDelta {
    fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.maps.doorStates.doorId", &self.door_id)?;

        if self.open.is_none() && self.locked.is_none() && self.state_flags.is_empty() {
            return Err(RuntimeSaveDeltaValidationError::EmptyDelta {
                collection: "door",
                id: self.door_id.clone(),
            });
        }

        validate_state_flags("deltas.maps.doorStates.stateFlags", &self.state_flags)
    }
}

impl RuntimeEntityDelta {
    fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.entities.entityId", &self.entity_id)?;
        require_non_empty("deltas.entities.contentVersion", &self.content_version)?;
        require_non_empty("deltas.entities.contentHash", &self.content_hash)?;
        validate_optional_non_empty("deltas.entities.mapId", self.map_id.as_deref())?;

        if let Some(position) = self.position {
            validate_position("deltas.entities.position", position)?;
        }

        if self.map_id.is_none()
            && self.position.is_none()
            && self.facing.is_none()
            && self.visible.is_none()
            && self.component_states.is_empty()
            && self.state_flags.is_empty()
        {
            return Err(RuntimeSaveDeltaValidationError::EmptyDelta {
                collection: "entity",
                id: self.entity_id.clone(),
            });
        }

        validate_component_states(&self.entity_id, &self.component_states)?;
        validate_state_flags("deltas.entities.stateFlags", &self.state_flags)
    }
}

impl RuntimeComponentStateDelta {
    fn validate(&self, entity_id: &str) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty(
            "deltas.entities.componentStates.componentId",
            &self.component_id,
        )?;
        require_non_empty(
            "deltas.entities.componentStates.componentKind",
            &self.component_kind,
        )?;

        if self.state.is_null() {
            return Err(RuntimeSaveDeltaValidationError::InvalidComponentState {
                entity_id: entity_id.to_string(),
                component_id: self.component_id.clone(),
            });
        }

        Ok(())
    }
}

impl RuntimeStateFlagDelta {
    fn validate(&self, owner: &str) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty(&format!("{owner}.scope"), &self.scope)?;
        require_non_empty(&format!("{owner}.key"), &self.key)?;
        self.value.validate(&format!("{owner}.value"))
    }
}

impl RuntimeStateValue {
    fn validate(&self, field: &str) -> Result<(), RuntimeSaveDeltaValidationError> {
        match self {
            Self::Bool(_) => Ok(()),
            Self::Number(value) if value.is_finite() => Ok(()),
            Self::Number(_) => Err(RuntimeSaveDeltaValidationError::InvalidStateValue {
                field: field.to_string(),
            }),
            Self::Text(value) if !value.trim().is_empty() => Ok(()),
            Self::Text(_) => Err(RuntimeSaveDeltaValidationError::InvalidStateValue {
                field: field.to_string(),
            }),
        }
    }
}

impl RuntimeInventoryDelta {
    fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.inventory.inventoryId", &self.inventory_id)?;
        require_non_empty("deltas.inventory.itemId", &self.item_id)?;

        if self.quantity_delta == 0 {
            return Err(RuntimeSaveDeltaValidationError::InvalidInventoryQuantity {
                inventory_id: self.inventory_id.clone(),
                item_id: self.item_id.clone(),
            });
        }

        Ok(())
    }
}

impl RuntimeAssetInstanceDelta {
    fn validate(&self) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty("deltas.assetInstances.instanceId", &self.instance_id)?;
        require_non_empty("deltas.assetInstances.assetId", &self.asset_id)?;
        require_non_empty(
            "deltas.assetInstances.contentVersion",
            &self.content_version,
        )?;
        require_non_empty("deltas.assetInstances.contentHash", &self.content_hash)?;
        validate_optional_non_empty("deltas.assetInstances.mapId", self.map_id.as_deref())?;

        if self.map_id.is_none() && self.visible.is_none() && self.state_flags.is_empty() {
            return Err(RuntimeSaveDeltaValidationError::EmptyDelta {
                collection: "asset instance",
                id: self.instance_id.clone(),
            });
        }

        validate_state_flags("deltas.assetInstances.stateFlags", &self.state_flags)
    }
}

fn validate_content_refs(
    collection: &'static str,
    refs: &[RuntimeSaveContentRef],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for content_ref in refs {
        content_ref.validate(collection)?;
        if !seen.insert(content_ref.id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection,
                id: content_ref.id.clone(),
            });
        }
    }

    Ok(())
}

impl RuntimeSaveContentRef {
    fn validate(&self, owner: &str) -> Result<(), RuntimeSaveDeltaValidationError> {
        require_non_empty(&format!("{owner}.id"), &self.id)?;
        require_non_empty(&format!("{owner}.contentVersion"), &self.content_version)?;
        require_non_empty(&format!("{owner}.contentHash"), &self.content_hash)
    }
}

fn validate_map_deltas(maps: &[RuntimeMapDelta]) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for map in maps {
        map.validate()?;
        if !seen.insert(map.map_id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "map delta",
                id: map.map_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_layer_overrides(
    map_id: &str,
    layers: &[RuntimeLayerOverrideDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for layer in layers {
        layer.validate(map_id)?;
        if !seen.insert(layer.layer_id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "layer override",
                id: layer.layer_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_door_states(
    _map_id: &str,
    doors: &[RuntimeDoorStateDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for door in doors {
        door.validate()?;
        if !seen.insert(door.door_id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "door state",
                id: door.door_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_entity_deltas(
    entities: &[RuntimeEntityDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for entity in entities {
        entity.validate()?;
        if !seen.insert(entity.entity_id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "entity delta",
                id: entity.entity_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_component_states(
    entity_id: &str,
    components: &[RuntimeComponentStateDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for component in components {
        component.validate(entity_id)?;
        if !seen.insert(component.component_id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "component state",
                id: component.component_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_state_flags(
    owner: &str,
    flags: &[RuntimeStateFlagDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for flag in flags {
        flag.validate(owner)?;
        let id = format!("{}:{}", flag.scope, flag.key);
        if !seen.insert(id.clone()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "state flag",
                id,
            });
        }
    }

    Ok(())
}

fn validate_inventory_deltas(
    inventory: &[RuntimeInventoryDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for item in inventory {
        item.validate()?;
        let id = format!("{}:{}", item.inventory_id, item.item_id);
        if !seen.insert(id.clone()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "inventory delta",
                id,
            });
        }
    }

    Ok(())
}

fn validate_asset_instance_deltas(
    instances: &[RuntimeAssetInstanceDelta],
) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for instance in instances {
        instance.validate()?;
        if !seen.insert(instance.instance_id.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "asset instance delta",
                id: instance.instance_id.clone(),
            });
        }
    }

    Ok(())
}

fn validate_tags(owner: &str, tags: &[String]) -> Result<(), RuntimeSaveDeltaValidationError> {
    let mut seen = HashSet::new();

    for tag in tags {
        require_non_empty(&format!("{owner}[]"), tag)?;
        if !seen.insert(tag.as_str()) {
            return Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "tag",
                id: tag.clone(),
            });
        }
    }

    Ok(())
}

fn validate_position(
    field: &str,
    position: ScenePosition,
) -> Result<(), RuntimeSaveDeltaValidationError> {
    if position.x.is_finite() && position.y.is_finite() && position.z.is_finite() {
        Ok(())
    } else {
        Err(RuntimeSaveDeltaValidationError::InvalidPosition {
            field: field.to_string(),
        })
    }
}

fn validate_optional_non_empty(
    field: &str,
    value: Option<&str>,
) -> Result<(), RuntimeSaveDeltaValidationError> {
    if value.is_some_and(|value| value.trim().is_empty()) {
        Err(RuntimeSaveDeltaValidationError::EmptyField {
            field: field.to_string(),
        })
    } else {
        Ok(())
    }
}

fn require_non_empty(
    field: impl Into<String>,
    value: &str,
) -> Result<(), RuntimeSaveDeltaValidationError> {
    if value.trim().is_empty() {
        Err(RuntimeSaveDeltaValidationError::EmptyField {
            field: field.into(),
        })
    } else {
        Ok(())
    }
}

fn push_project_mismatch(
    save: &RuntimeSaveDelta,
    current: &RuntimeSaveContentManifest,
    mismatches: &mut Vec<RuntimeSaveContentMismatch>,
) {
    let status = if save.project_id != current.project_id {
        Some(RuntimeSaveContentMismatchStatus::ProjectIdMismatch)
    } else if save.project_content_version != current.project_content_version {
        Some(RuntimeSaveContentMismatchStatus::MismatchedVersion)
    } else if save.project_content_hash != current.project_content_hash {
        Some(RuntimeSaveContentMismatchStatus::MismatchedHash)
    } else {
        None
    };

    if let Some(status) = status {
        mismatches.push(RuntimeSaveContentMismatch {
            kind: RuntimeSaveContentKind::Project,
            id: save.project_id.clone(),
            status,
            saved_content_version: save.project_content_version.clone(),
            current_content_version: Some(current.project_content_version.clone()),
            saved_content_hash: save.project_content_hash.clone(),
            current_content_hash: Some(current.project_content_hash.clone()),
        });
    }
}

fn push_ref_mismatches(
    kind: RuntimeSaveContentKind,
    saved: &[RuntimeSaveContentRef],
    current: &[RuntimeSaveContentRef],
    mismatches: &mut Vec<RuntimeSaveContentMismatch>,
) {
    let current_by_id = current
        .iter()
        .map(|content_ref| (content_ref.id.as_str(), content_ref))
        .collect::<HashMap<_, _>>();

    for saved_ref in saved {
        let Some(current_ref) = current_by_id.get(saved_ref.id.as_str()) else {
            mismatches.push(RuntimeSaveContentMismatch {
                kind,
                id: saved_ref.id.clone(),
                status: RuntimeSaveContentMismatchStatus::MissingCurrentContent,
                saved_content_version: saved_ref.content_version.clone(),
                current_content_version: None,
                saved_content_hash: saved_ref.content_hash.clone(),
                current_content_hash: None,
            });
            continue;
        };

        let status = if saved_ref.content_version != current_ref.content_version {
            Some(RuntimeSaveContentMismatchStatus::MismatchedVersion)
        } else if saved_ref.content_hash != current_ref.content_hash {
            Some(RuntimeSaveContentMismatchStatus::MismatchedHash)
        } else {
            None
        };

        if let Some(status) = status {
            mismatches.push(RuntimeSaveContentMismatch {
                kind,
                id: saved_ref.id.clone(),
                status,
                saved_content_version: saved_ref.content_version.clone(),
                current_content_version: Some(current_ref.content_version.clone()),
                saved_content_hash: saved_ref.content_hash.clone(),
                current_content_hash: Some(current_ref.content_hash.clone()),
            });
        }
    }
}

pub fn sample_runtime_save_delta() -> RuntimeSaveDelta {
    RuntimeSaveDelta {
        save_schema_version: RUNTIME_SAVE_DELTA_SCHEMA_VERSION,
        save_id: "save.delta.village.slot-1".to_string(),
        engine_version: "0.1.0".to_string(),
        runtime_version: "0.1.0".to_string(),
        project_id: "my-game".to_string(),
        project_content_version: "content.v1".to_string(),
        project_content_hash: "fnv1a64:project-v1".to_string(),
        created_at_utc: "2026-05-28T18:30:00Z".to_string(),
        updated_at_utc: "2026-05-28T19:12:00Z".to_string(),
        playtime_seconds: 2520.0,
        content: sample_runtime_save_content_manifest(),
        migration: RuntimeSaveMigrationMetadata {
            status: RuntimeSaveMigrationStatus::Current,
            from_save_schema_version: None,
            to_save_schema_version: None,
            migration_id: None,
            notes: vec!["migration execution is deferred".to_string()],
        },
        deltas: RuntimeSaveDeltaSet {
            player: RuntimePlayerDelta {
                entity_id: "entity.player".to_string(),
                current_map_id: "map.village".to_string(),
                spawn_id: Some("spawn.village.start".to_string()),
                position: ScenePosition {
                    x: 6.0,
                    y: 4.0,
                    z: 1.0,
                },
                facing: FacingDirection::South,
            },
            maps: vec![RuntimeMapDelta {
                map_id: "map.village".to_string(),
                content_version: "map.village.v1".to_string(),
                content_hash: "fnv1a64:map-village-v1".to_string(),
                layer_overrides: vec![RuntimeLayerOverrideDelta {
                    layer_id: "roof".to_string(),
                    visible: Some(false),
                    opacity: Some(0.35),
                }],
                door_states: vec![RuntimeDoorStateDelta {
                    door_id: "door.house.front".to_string(),
                    open: Some(true),
                    locked: Some(false),
                    state_flags: vec![RuntimeStateFlagDelta {
                        scope: "door".to_string(),
                        key: "visited".to_string(),
                        value: RuntimeStateValue::Bool(true),
                    }],
                }],
            }],
            entities: vec![RuntimeEntityDelta {
                entity_id: "entity.npc.guide".to_string(),
                content_version: "entity.guide.v1".to_string(),
                content_hash: "fnv1a64:entity-guide-v1".to_string(),
                map_id: Some("map.village".to_string()),
                position: Some(ScenePosition {
                    x: 8.75,
                    y: 6.0,
                    z: 1.0,
                }),
                facing: Some(FacingDirection::West),
                visible: Some(true),
                component_states: vec![RuntimeComponentStateDelta {
                    component_id: "component.wander".to_string(),
                    component_kind: "boundedWander".to_string(),
                    state: serde_json::json!({
                        "mood": "friendly",
                        "step": 3
                    }),
                }],
                state_flags: vec![RuntimeStateFlagDelta {
                    scope: "npc".to_string(),
                    key: "talked".to_string(),
                    value: RuntimeStateValue::Bool(true),
                }],
            }],
            state_flags: vec![RuntimeStateFlagDelta {
                scope: "quest".to_string(),
                key: "introComplete".to_string(),
                value: RuntimeStateValue::Bool(true),
            }],
            inventory: vec![RuntimeInventoryDelta {
                inventory_id: "inventory.player".to_string(),
                item_id: "item.apple".to_string(),
                quantity_delta: 2,
            }],
            asset_instances: vec![RuntimeAssetInstanceDelta {
                instance_id: "asset-instance.torch.1".to_string(),
                asset_id: "asset.torch".to_string(),
                content_version: "asset.torch.v1".to_string(),
                content_hash: "fnv1a64:asset-torch-v1".to_string(),
                map_id: Some("map.village".to_string()),
                visible: Some(false),
                state_flags: vec![RuntimeStateFlagDelta {
                    scope: "material".to_string(),
                    key: "burned".to_string(),
                    value: RuntimeStateValue::Bool(true),
                }],
            }],
        },
        tags: vec!["sample".to_string(), "delta".to_string()],
    }
}

pub fn sample_runtime_save_content_manifest() -> RuntimeSaveContentManifest {
    RuntimeSaveContentManifest {
        project_id: "my-game".to_string(),
        project_content_version: "content.v1".to_string(),
        project_content_hash: "fnv1a64:project-v1".to_string(),
        maps: vec![
            RuntimeSaveContentRef {
                id: "map.village".to_string(),
                content_version: "map.village.v1".to_string(),
                content_hash: "fnv1a64:map-village-v1".to_string(),
            },
            RuntimeSaveContentRef {
                id: "map.house-interior".to_string(),
                content_version: "map.house-interior.v1".to_string(),
                content_hash: "fnv1a64:map-house-interior-v1".to_string(),
            },
        ],
        entities: vec![
            RuntimeSaveContentRef {
                id: "entity.player".to_string(),
                content_version: "entity.player.v1".to_string(),
                content_hash: "fnv1a64:entity-player-v1".to_string(),
            },
            RuntimeSaveContentRef {
                id: "entity.npc.guide".to_string(),
                content_version: "entity.guide.v1".to_string(),
                content_hash: "fnv1a64:entity-guide-v1".to_string(),
            },
            RuntimeSaveContentRef {
                id: "entity.sign.welcome".to_string(),
                content_version: "entity.sign.v1".to_string(),
                content_hash: "fnv1a64:entity-sign-v1".to_string(),
            },
            RuntimeSaveContentRef {
                id: "entity.door.house".to_string(),
                content_version: "entity.door.v1".to_string(),
                content_hash: "fnv1a64:entity-door-v1".to_string(),
            },
        ],
        assets: vec![
            RuntimeSaveContentRef {
                id: "asset.hero".to_string(),
                content_version: "asset.hero.v1".to_string(),
                content_hash: "fnv1a64:asset-hero-v1".to_string(),
            },
            RuntimeSaveContentRef {
                id: "asset.torch".to_string(),
                content_version: "asset.torch.v1".to_string(),
                content_hash: "fnv1a64:asset-torch-v1".to_string(),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn sample_runtime_save_delta_validates() {
        let save = sample_runtime_save_delta();

        save.validate()
            .expect("sample runtime save delta should validate");
        assert_eq!(save.save_schema_version, RUNTIME_SAVE_DELTA_SCHEMA_VERSION);
        assert_eq!(save.deltas.maps[0].layer_overrides[0].layer_id, "roof");
    }

    #[test]
    fn sample_runtime_save_delta_round_trips_json() {
        let save = sample_runtime_save_delta();
        let json = serde_json::to_string_pretty(&save).expect("delta save should serialize");
        let loaded: RuntimeSaveDelta =
            serde_json::from_str(&json).expect("delta save should deserialize");

        assert_eq!(loaded, save);
        loaded
            .validate()
            .expect("round-tripped delta save should validate");
    }

    #[test]
    fn sample_runtime_save_delta_file_validates() {
        let save: RuntimeSaveDelta = serde_json::from_str(include_str!(
            "../../../samples/saves/village.save-delta.json"
        ))
        .expect("sample delta save should deserialize");

        save.validate().expect("sample delta save should validate");
    }

    #[test]
    fn validation_accepts_visibility_and_opacity_layer_deltas() {
        let mut save = sample_runtime_save_delta();
        save.deltas.maps[0].layer_overrides = vec![
            RuntimeLayerOverrideDelta {
                layer_id: "roof".to_string(),
                visible: Some(false),
                opacity: None,
            },
            RuntimeLayerOverrideDelta {
                layer_id: "fog".to_string(),
                visible: None,
                opacity: Some(0.5),
            },
        ];

        save.validate()
            .expect("visibility-only and opacity-only layer deltas should validate");
    }

    #[test]
    fn runtime_save_delta_schema_is_valid_json_document() {
        let schema: Value = serde_json::from_str(include_str!(
            "../../../schemas/tiles-runtime-save-delta.schema.json"
        ))
        .expect("runtime save delta schema should parse");

        assert_eq!(
            schema["$id"],
            "https://tiles-engine.dev/schemas/tiles-runtime-save-delta.schema.json"
        );
    }

    #[test]
    fn content_mismatch_detection_reports_versions_hashes_and_missing_refs() {
        let save = sample_runtime_save_delta();
        let mut current = sample_runtime_save_content_manifest();
        current.project_content_hash = "fnv1a64:project-v2".to_string();
        current.maps[0].content_version = "map.village.v2".to_string();
        current.assets.pop();

        let mismatches = save.detect_content_mismatches(&current);

        assert!(mismatches.iter().any(|mismatch| {
            mismatch.kind == RuntimeSaveContentKind::Project
                && mismatch.status == RuntimeSaveContentMismatchStatus::MismatchedHash
                && mismatch.current_content_hash.as_deref() == Some("fnv1a64:project-v2")
        }));
        assert!(mismatches.iter().any(|mismatch| {
            mismatch.kind == RuntimeSaveContentKind::Map
                && mismatch.id == "map.village"
                && mismatch.status == RuntimeSaveContentMismatchStatus::MismatchedVersion
                && mismatch.current_content_version.as_deref() == Some("map.village.v2")
        }));
        assert!(mismatches.iter().any(|mismatch| {
            mismatch.kind == RuntimeSaveContentKind::Asset
                && mismatch.id == "asset.torch"
                && mismatch.status == RuntimeSaveContentMismatchStatus::MissingCurrentContent
                && mismatch.current_content_hash.is_none()
        }));
    }

    #[test]
    fn validation_rejects_duplicate_content_refs() {
        let mut save = sample_runtime_save_delta();
        save.content.maps[1].id = save.content.maps[0].id.clone();

        assert!(matches!(
            save.validate(),
            Err(RuntimeSaveDeltaValidationError::DuplicateId {
                collection: "maps",
                id
            }) if id == "map.village"
        ));
    }

    #[test]
    fn validation_rejects_invalid_layer_opacity() {
        let mut save = sample_runtime_save_delta();
        save.deltas.maps[0].layer_overrides[0].opacity = Some(1.5);

        assert!(matches!(
            save.validate(),
            Err(RuntimeSaveDeltaValidationError::InvalidOpacity { map_id, layer_id })
                if map_id == "map.village" && layer_id == "roof"
        ));
    }

    #[test]
    fn validation_rejects_empty_asset_instance_delta() {
        let mut save = sample_runtime_save_delta();
        save.deltas.asset_instances[0].map_id = None;
        save.deltas.asset_instances[0].visible = None;
        save.deltas.asset_instances[0].state_flags.clear();

        assert!(matches!(
            save.validate(),
            Err(RuntimeSaveDeltaValidationError::EmptyDelta { collection, id })
                if collection == "asset instance" && id == "asset-instance.torch.1"
        ));
    }
}
