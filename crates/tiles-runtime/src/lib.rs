use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
    fmt,
};

use serde::{Deserialize, Serialize};
use tiles_core::{
    sample_house_interior_map, sample_village_map, sample_village_scene, FacingDirection, GridRect,
    InteractionTriggerShape, NpcBehaviorKind, RuntimeLayerOverrideDelta, RuntimeMapDelta,
    RuntimeSaveContentManifest, RuntimeSaveDelta, RuntimeSaveDeltaValidationError, SceneComponent,
    SceneDocument, SceneEntity, ScenePosition, SceneValidationError, TileMap,
    TileMapValidationError,
};

pub mod domain_actions;
pub mod generic_interactions;
pub mod lighting_queries;
pub mod menus;
pub use domain_actions::*;
pub use generic_interactions::*;
pub use lighting_queries::*;
pub use menus::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeRuntimeBoundary {
    pub game_loop_owner: String,
    pub simulation_owner: String,
    pub packaged_game_owner: String,
    pub editor_role: String,
    pub systems: Vec<RuntimeSystem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeSystem {
    WorldState,
    Movement,
    Animation,
    InteractionRules,
    DomainActionEvaluator,
    LightingQueries,
    MapTransitions,
    LayerStateActions,
    AiSchedulesPlanned,
    TimeAndLightingPlanned,
    ParticlesPlanned,
}

pub fn native_runtime_boundary() -> NativeRuntimeBoundary {
    NativeRuntimeBoundary {
        game_loop_owner: "Rust owns the native game loop".to_string(),
        simulation_owner: "Rust owns simulation and world state".to_string(),
        packaged_game_owner: "Rust runtime owns exported games".to_string(),
        editor_role: "React edits data and sends commands through Tauri".to_string(),
        systems: vec![
            RuntimeSystem::WorldState,
            RuntimeSystem::Movement,
            RuntimeSystem::Animation,
            RuntimeSystem::InteractionRules,
            RuntimeSystem::DomainActionEvaluator,
            RuntimeSystem::LightingQueries,
            RuntimeSystem::MapTransitions,
            RuntimeSystem::LayerStateActions,
            RuntimeSystem::AiSchedulesPlanned,
            RuntimeSystem::TimeAndLightingPlanned,
            RuntimeSystem::ParticlesPlanned,
        ],
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePreviewState {
    pub active_map_id: String,
    pub player: RuntimePlayer,
    pub npcs: Vec<RuntimeNpc>,
    pub interaction_log: Vec<RuntimeInteractionEvent>,
    pub portal_transitions: Vec<RuntimePortalTransition>,
    pub dialogue_requests: Vec<RuntimeDialogueRequest>,
    pub particle_requests: Vec<RuntimeParticleRequest>,
    pub layer_states: Vec<RuntimeLayerState>,
    pub pending_persistent_layer_changes: Vec<RuntimePersistentLayerChange>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePlayer {
    pub entity_id: String,
    pub position: ScenePosition,
    pub facing: FacingDirection,
    pub speed_units_per_second: f32,
    pub interaction_radius: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeNpc {
    pub entity_id: String,
    pub position: ScenePosition,
    pub home_position: ScenePosition,
    pub behavior: NpcBehaviorKind,
    pub wander_radius: f32,
    pub elapsed_seconds: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInteractionEvent {
    pub trigger_id: String,
    pub prompt_id: Option<String>,
    pub event_id: Option<String>,
    pub target_entity_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePortalTransition {
    pub portal_id: String,
    pub from_map_id: String,
    pub to_map_id: String,
    pub spawn: ScenePosition,
    pub facing: FacingDirection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDialogueRequest {
    pub action_id: String,
    pub dialogue_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeParticleRequest {
    pub action_id: String,
    pub emitter_id: String,
    pub target_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeLayerState {
    pub map_id: String,
    pub layer_id: String,
    pub visible: bool,
    pub opacity: f32,
    pub persistence: RuntimeLayerPersistenceMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimePersistentLayerChange {
    pub map_id: String,
    pub layer_id: String,
    pub visible: Option<bool>,
    pub opacity: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeLayerPersistenceMode {
    Temporary,
    Session,
    Persistent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "camelCase")]
pub enum RuntimeLayerAction {
    SetLayerVisibility(SetLayerVisibilityAction),
    SetLayerOpacity(SetLayerOpacityAction),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLayerVisibilityAction {
    pub map_id: String,
    pub layer_id: String,
    pub visible: bool,
    pub persistence: RuntimeLayerPersistenceMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLayerOpacityAction {
    pub map_id: String,
    pub layer_id: String,
    pub opacity: f32,
    pub persistence: RuntimeLayerPersistenceMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeLayerActionKind {
    SetLayerVisibility,
    SetLayerOpacity,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeLayerActionResult {
    pub action: RuntimeLayerActionKind,
    pub previous_state: RuntimeLayerState,
    pub state: RuntimeLayerState,
    pub persistent_intent_recorded: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeMoveDirection {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RuntimePreviewError {
    InvalidScene(SceneValidationError),
    InvalidMap(TileMapValidationError),
    MissingMap { map_id: String },
    MissingPlayerSpawn,
    MissingPlayerController,
    MissingActiveMap { map_id: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeLayerActionError {
    MissingMap { map_id: String },
    MissingLayer { map_id: String, layer_id: String },
    InvalidOpacity { opacity: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeLayerSaveDeltaError {
    InvalidSaveDelta {
        source: RuntimeSaveDeltaValidationError,
    },
    MissingMapContentRef {
        map_id: String,
    },
    MissingMap {
        map_id: String,
    },
    MissingLayer {
        map_id: String,
        layer_id: String,
    },
    InvalidOpacity {
        opacity: f32,
    },
}

impl fmt::Display for RuntimePreviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScene(error) => write!(formatter, "invalid preview scene: {error}"),
            Self::InvalidMap(error) => write!(formatter, "invalid preview map: {error}"),
            Self::MissingMap { map_id } => {
                write!(formatter, "preview scene references missing map `{map_id}`")
            }
            Self::MissingPlayerSpawn => write!(formatter, "preview scene needs a player spawn"),
            Self::MissingPlayerController => {
                write!(formatter, "preview scene needs a player controller")
            }
            Self::MissingActiveMap { map_id } => {
                write!(formatter, "runtime active map `{map_id}` is not loaded")
            }
        }
    }
}

impl Error for RuntimePreviewError {}

impl fmt::Display for RuntimeLayerActionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingMap { map_id } => {
                write!(formatter, "layer action references missing map `{map_id}`")
            }
            Self::MissingLayer { map_id, layer_id } => write!(
                formatter,
                "layer action references missing layer `{layer_id}` on map `{map_id}`"
            ),
            Self::InvalidOpacity { opacity } => write!(
                formatter,
                "layer opacity {opacity} must be finite and between 0.0 and 1.0"
            ),
        }
    }
}

impl Error for RuntimeLayerActionError {}

impl fmt::Display for RuntimeLayerSaveDeltaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSaveDelta { source } => {
                write!(formatter, "runtime save delta is invalid: {source}")
            }
            Self::MissingMapContentRef { map_id } => write!(
                formatter,
                "runtime layer save delta references missing map content ref `{map_id}`"
            ),
            Self::MissingMap { map_id } => write!(
                formatter,
                "runtime layer save delta references missing map `{map_id}`"
            ),
            Self::MissingLayer { map_id, layer_id } => write!(
                formatter,
                "runtime layer save delta references missing layer `{layer_id}` on map `{map_id}`"
            ),
            Self::InvalidOpacity { opacity } => write!(
                formatter,
                "runtime layer save delta opacity {opacity} must be finite and between 0.0 and 1.0"
            ),
        }
    }
}

impl Error for RuntimeLayerSaveDeltaError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidSaveDelta { source } => Some(source),
            _ => None,
        }
    }
}

impl From<RuntimeLayerActionError> for RuntimeLayerSaveDeltaError {
    fn from(error: RuntimeLayerActionError) -> Self {
        match error {
            RuntimeLayerActionError::MissingMap { map_id } => Self::MissingMap { map_id },
            RuntimeLayerActionError::MissingLayer { map_id, layer_id } => {
                Self::MissingLayer { map_id, layer_id }
            }
            RuntimeLayerActionError::InvalidOpacity { opacity } => Self::InvalidOpacity { opacity },
        }
    }
}

pub struct RuntimePreview {
    scene: SceneDocument,
    maps: HashMap<String, TileMap>,
    state: RuntimePreviewState,
}

impl RuntimePreview {
    pub fn new(scene: SceneDocument, maps: Vec<TileMap>) -> Result<Self, RuntimePreviewError> {
        scene
            .validate()
            .map_err(RuntimePreviewError::InvalidScene)?;

        let mut maps_by_id = HashMap::new();

        for map in maps {
            map.validate().map_err(RuntimePreviewError::InvalidMap)?;
            maps_by_id.insert(map.id.clone(), map);
        }

        for map_id in &scene.map_ids {
            if !maps_by_id.contains_key(map_id) {
                return Err(RuntimePreviewError::MissingMap {
                    map_id: map_id.clone(),
                });
            }
        }

        let spawn = find_player_spawn(&scene).ok_or(RuntimePreviewError::MissingPlayerSpawn)?;
        let controller =
            find_player_controller(&scene).ok_or(RuntimePreviewError::MissingPlayerController)?;
        let npcs = scene
            .entities
            .iter()
            .filter_map(runtime_npc_from_entity)
            .collect();

        let layer_states = initial_layer_states(&maps_by_id);

        Ok(Self {
            maps: maps_by_id,
            state: RuntimePreviewState {
                active_map_id: spawn.map_id.clone(),
                player: RuntimePlayer {
                    entity_id: controller.id.clone(),
                    position: spawn.position,
                    facing: spawn.facing,
                    speed_units_per_second: player_speed(controller),
                    interaction_radius: player_interaction_radius(controller),
                },
                npcs,
                interaction_log: Vec::new(),
                portal_transitions: Vec::new(),
                dialogue_requests: Vec::new(),
                particle_requests: Vec::new(),
                layer_states,
                pending_persistent_layer_changes: Vec::new(),
            },
            scene,
        })
    }

    pub fn sample() -> Result<Self, RuntimePreviewError> {
        Self::new(
            sample_village_scene(),
            vec![sample_village_map(), sample_house_interior_map()],
        )
    }

    pub fn state(&self) -> &RuntimePreviewState {
        &self.state
    }

    pub fn set_player_position(&mut self, position: ScenePosition) {
        self.state.player.position = position;
    }

    pub fn move_player(
        &mut self,
        direction: RuntimeMoveDirection,
    ) -> Result<bool, RuntimePreviewError> {
        let (dx, dy, facing) = match direction {
            RuntimeMoveDirection::North => (0.0, -1.0, FacingDirection::North),
            RuntimeMoveDirection::South => (0.0, 1.0, FacingDirection::South),
            RuntimeMoveDirection::East => (1.0, 0.0, FacingDirection::East),
            RuntimeMoveDirection::West => (-1.0, 0.0, FacingDirection::West),
        };
        let target = ScenePosition {
            x: self.state.player.position.x + dx,
            y: self.state.player.position.y + dy,
            z: self.state.player.position.z,
        };

        self.state.player.facing = facing;

        if self.is_blocked(target)? {
            return Ok(false);
        }

        self.state.player.position = target;
        Ok(true)
    }

    pub fn update_npcs(&mut self, delta_seconds: f32) {
        let delta_seconds = delta_seconds.max(0.0);

        for npc in &mut self.state.npcs {
            if npc.behavior != NpcBehaviorKind::BoundedWander {
                continue;
            }

            npc.elapsed_seconds += delta_seconds;
            let direction = if (npc.elapsed_seconds as u32) % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let offset = (npc.elapsed_seconds.fract() * npc.wander_radius).max(0.25);
            npc.position.x = (npc.home_position.x + direction * offset).clamp(
                npc.home_position.x - npc.wander_radius,
                npc.home_position.x + npc.wander_radius,
            );
        }
    }

    pub fn activate_interaction(&mut self) -> Option<RuntimeInteractionEvent> {
        let player_position = self.state.player.position;

        let event = self
            .scene
            .entities
            .iter()
            .filter(|entity| entity.map_id == self.state.active_map_id)
            .find_map(|entity| interaction_event_if_near(entity, player_position))?;

        self.state.interaction_log.push(event.clone());
        Some(event)
    }

    pub fn try_portal_transition(&mut self) -> Option<RuntimePortalTransition> {
        let player_position = self.state.player.position;
        let from_map_id = self.state.active_map_id.clone();

        let transition = self
            .scene
            .entities
            .iter()
            .filter(|entity| entity.map_id == from_map_id)
            .find_map(|entity| {
                portal_transition_if_overlapping(entity, player_position, &from_map_id)
            })?;

        self.state.active_map_id = transition.to_map_id.clone();
        self.state.player.position = transition.spawn;
        self.state.player.facing = transition.facing;
        self.state.portal_transitions.push(transition.clone());

        Some(transition)
    }

    pub fn apply_layer_action(
        &mut self,
        action: RuntimeLayerAction,
    ) -> Result<RuntimeLayerActionResult, RuntimeLayerActionError> {
        match action {
            RuntimeLayerAction::SetLayerVisibility(action) => self.set_layer_visibility(action),
            RuntimeLayerAction::SetLayerOpacity(action) => self.set_layer_opacity(action),
        }
    }

    pub fn reset_temporary_layer_state_changes(&mut self) {
        let defaults = initial_layer_states(&self.maps)
            .into_iter()
            .map(|state| ((state.map_id.clone(), state.layer_id.clone()), state))
            .collect::<HashMap<_, _>>();

        for state in &mut self.state.layer_states {
            if state.persistence != RuntimeLayerPersistenceMode::Temporary {
                continue;
            }

            if let Some(default_state) =
                defaults.get(&(state.map_id.clone(), state.layer_id.clone()))
            {
                *state = default_state.clone();
            }
        }
    }

    pub fn persistent_layer_map_deltas(
        &self,
        content: &RuntimeSaveContentManifest,
    ) -> Result<Vec<RuntimeMapDelta>, RuntimeLayerSaveDeltaError> {
        content
            .validate()
            .map_err(|source| RuntimeLayerSaveDeltaError::InvalidSaveDelta { source })?;

        let content_by_map = content
            .maps
            .iter()
            .map(|content_ref| (content_ref.id.as_str(), content_ref))
            .collect::<HashMap<_, _>>();
        let mut maps = BTreeMap::<String, RuntimeMapDelta>::new();

        for change in self.collect_persistent_layer_changes() {
            self.ensure_layer_exists(&change.map_id, &change.layer_id)?;
            let content_ref = content_by_map.get(change.map_id.as_str()).ok_or_else(|| {
                RuntimeLayerSaveDeltaError::MissingMapContentRef {
                    map_id: change.map_id.clone(),
                }
            })?;

            maps.entry(change.map_id.clone())
                .or_insert_with(|| RuntimeMapDelta {
                    map_id: change.map_id.clone(),
                    content_version: content_ref.content_version.clone(),
                    content_hash: content_ref.content_hash.clone(),
                    layer_overrides: Vec::new(),
                    door_states: Vec::new(),
                })
                .layer_overrides
                .push(RuntimeLayerOverrideDelta {
                    layer_id: change.layer_id,
                    visible: change.visible,
                    opacity: change.opacity,
                });
        }

        let mut maps = maps.into_values().collect::<Vec<_>>();
        for map in &mut maps {
            map.layer_overrides
                .sort_by(|left, right| left.layer_id.cmp(&right.layer_id));
        }

        Ok(maps)
    }

    pub fn write_persistent_layer_changes_to_save_delta(
        &self,
        save: &mut RuntimeSaveDelta,
    ) -> Result<(), RuntimeLayerSaveDeltaError> {
        let map_deltas = self.persistent_layer_map_deltas(&save.content)?;

        for map_delta in map_deltas {
            upsert_runtime_map_layer_delta(&mut save.deltas.maps, map_delta);
        }

        save.deltas
            .maps
            .sort_by(|left, right| left.map_id.cmp(&right.map_id));
        save.validate()
            .map_err(|source| RuntimeLayerSaveDeltaError::InvalidSaveDelta { source })
    }

    pub fn restore_layer_state_from_save_delta(
        &mut self,
        save: &RuntimeSaveDelta,
    ) -> Result<usize, RuntimeLayerSaveDeltaError> {
        save.validate()
            .map_err(|source| RuntimeLayerSaveDeltaError::InvalidSaveDelta { source })?;

        let mut restored = 0;

        for map_delta in &save.deltas.maps {
            for layer_override in &map_delta.layer_overrides {
                self.ensure_layer_exists(&map_delta.map_id, &layer_override.layer_id)?;
                let state = self.layer_state_mut(&map_delta.map_id, &layer_override.layer_id)?;

                if let Some(visible) = layer_override.visible {
                    state.visible = visible;
                }
                if let Some(opacity) = layer_override.opacity {
                    state.opacity = opacity;
                }
                state.persistence = RuntimeLayerPersistenceMode::Persistent;
                restored += 1;
            }
        }

        Ok(restored)
    }

    fn set_layer_visibility(
        &mut self,
        action: SetLayerVisibilityAction,
    ) -> Result<RuntimeLayerActionResult, RuntimeLayerActionError> {
        self.ensure_layer_exists(&action.map_id, &action.layer_id)?;
        let state = self.layer_state_mut(&action.map_id, &action.layer_id)?;
        let previous_state = state.clone();
        state.visible = action.visible;
        state.persistence = action.persistence;
        let state = state.clone();
        let persistent_intent_recorded =
            if action.persistence == RuntimeLayerPersistenceMode::Persistent {
                self.record_persistent_layer_change(
                    &action.map_id,
                    &action.layer_id,
                    Some(action.visible),
                    None,
                );
                true
            } else {
                false
            };

        Ok(RuntimeLayerActionResult {
            action: RuntimeLayerActionKind::SetLayerVisibility,
            previous_state,
            state,
            persistent_intent_recorded,
        })
    }

    fn set_layer_opacity(
        &mut self,
        action: SetLayerOpacityAction,
    ) -> Result<RuntimeLayerActionResult, RuntimeLayerActionError> {
        if !action.opacity.is_finite() || !(0.0..=1.0).contains(&action.opacity) {
            return Err(RuntimeLayerActionError::InvalidOpacity {
                opacity: action.opacity,
            });
        }

        self.ensure_layer_exists(&action.map_id, &action.layer_id)?;
        let state = self.layer_state_mut(&action.map_id, &action.layer_id)?;
        let previous_state = state.clone();
        state.opacity = action.opacity;
        state.persistence = action.persistence;
        let state = state.clone();
        let persistent_intent_recorded =
            if action.persistence == RuntimeLayerPersistenceMode::Persistent {
                self.record_persistent_layer_change(
                    &action.map_id,
                    &action.layer_id,
                    None,
                    Some(action.opacity),
                );
                true
            } else {
                false
            };

        Ok(RuntimeLayerActionResult {
            action: RuntimeLayerActionKind::SetLayerOpacity,
            previous_state,
            state,
            persistent_intent_recorded,
        })
    }

    fn ensure_layer_exists(
        &self,
        map_id: &str,
        layer_id: &str,
    ) -> Result<(), RuntimeLayerActionError> {
        let map = self
            .maps
            .get(map_id)
            .ok_or_else(|| RuntimeLayerActionError::MissingMap {
                map_id: map_id.to_string(),
            })?;

        if !map.layers.iter().any(|layer| layer.id == layer_id) {
            return Err(RuntimeLayerActionError::MissingLayer {
                map_id: map_id.to_string(),
                layer_id: layer_id.to_string(),
            });
        }

        Ok(())
    }

    fn layer_state_mut(
        &mut self,
        map_id: &str,
        layer_id: &str,
    ) -> Result<&mut RuntimeLayerState, RuntimeLayerActionError> {
        self.state
            .layer_states
            .iter_mut()
            .find(|state| state.map_id == map_id && state.layer_id == layer_id)
            .ok_or_else(|| RuntimeLayerActionError::MissingLayer {
                map_id: map_id.to_string(),
                layer_id: layer_id.to_string(),
            })
    }

    fn record_persistent_layer_change(
        &mut self,
        map_id: &str,
        layer_id: &str,
        visible: Option<bool>,
        opacity: Option<f32>,
    ) {
        if let Some(change) = self
            .state
            .pending_persistent_layer_changes
            .iter_mut()
            .find(|change| change.map_id == map_id && change.layer_id == layer_id)
        {
            if visible.is_some() {
                change.visible = visible;
            }
            if opacity.is_some() {
                change.opacity = opacity;
            }
            return;
        }

        self.state
            .pending_persistent_layer_changes
            .push(RuntimePersistentLayerChange {
                map_id: map_id.to_string(),
                layer_id: layer_id.to_string(),
                visible,
                opacity,
            });
    }

    fn collect_persistent_layer_changes(&self) -> Vec<RuntimePersistentLayerChange> {
        let defaults = initial_layer_states(&self.maps)
            .into_iter()
            .map(|state| ((state.map_id.clone(), state.layer_id.clone()), state))
            .collect::<HashMap<_, _>>();
        let mut changes = BTreeMap::<(String, String), RuntimePersistentLayerChange>::new();

        for state in self
            .state
            .layer_states
            .iter()
            .filter(|state| state.persistence == RuntimeLayerPersistenceMode::Persistent)
        {
            let default = defaults.get(&(state.map_id.clone(), state.layer_id.clone()));
            let visible = default
                .filter(|default| default.visible != state.visible)
                .map(|_| state.visible);
            let opacity = default
                .filter(|default| layer_opacity_changed(default.opacity, state.opacity))
                .map(|_| state.opacity);

            if visible.is_none() && opacity.is_none() {
                continue;
            }

            changes.insert(
                (state.map_id.clone(), state.layer_id.clone()),
                RuntimePersistentLayerChange {
                    map_id: state.map_id.clone(),
                    layer_id: state.layer_id.clone(),
                    visible,
                    opacity,
                },
            );
        }

        for pending in &self.state.pending_persistent_layer_changes {
            let change = changes
                .entry((pending.map_id.clone(), pending.layer_id.clone()))
                .or_insert_with(|| RuntimePersistentLayerChange {
                    map_id: pending.map_id.clone(),
                    layer_id: pending.layer_id.clone(),
                    visible: None,
                    opacity: None,
                });

            if pending.visible.is_some() {
                change.visible = pending.visible;
            }
            if pending.opacity.is_some() {
                change.opacity = pending.opacity;
            }
        }

        changes
            .into_values()
            .filter(|change| change.visible.is_some() || change.opacity.is_some())
            .collect()
    }

    fn active_map(&self) -> Result<&TileMap, RuntimePreviewError> {
        self.maps.get(&self.state.active_map_id).ok_or_else(|| {
            RuntimePreviewError::MissingActiveMap {
                map_id: self.state.active_map_id.clone(),
            }
        })
    }

    fn is_blocked(&self, position: ScenePosition) -> Result<bool, RuntimePreviewError> {
        let map = self.active_map()?;
        let column = position.x.floor() as u32;
        let row = position.y.floor() as u32;

        if column >= map.grid.columns || row >= map.grid.rows {
            return Ok(true);
        }

        Ok(map
            .collisions
            .iter()
            .filter(|collision| collision.blocks_movement)
            .any(|collision| grid_point_in_rect(column, row, collision.rect)))
    }
}

pub fn sample_roof_entry_layer_actions() -> Vec<RuntimeLayerAction> {
    vec![
        RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
            map_id: "map.village".to_string(),
            layer_id: "decor".to_string(),
            opacity: 0.25,
            persistence: RuntimeLayerPersistenceMode::Temporary,
        }),
        RuntimeLayerAction::SetLayerVisibility(SetLayerVisibilityAction {
            map_id: "map.village".to_string(),
            layer_id: "overlays".to_string(),
            visible: false,
            persistence: RuntimeLayerPersistenceMode::Session,
        }),
    ]
}

fn initial_layer_states(maps: &HashMap<String, TileMap>) -> Vec<RuntimeLayerState> {
    let mut states = maps
        .iter()
        .flat_map(|(map_id, map)| {
            map.layers.iter().map(|layer| RuntimeLayerState {
                map_id: map_id.clone(),
                layer_id: layer.id.clone(),
                visible: layer.visible_by_default,
                opacity: layer.opacity,
                persistence: RuntimeLayerPersistenceMode::Session,
            })
        })
        .collect::<Vec<_>>();

    states.sort_by(|left, right| {
        left.map_id
            .cmp(&right.map_id)
            .then_with(|| left.layer_id.cmp(&right.layer_id))
    });
    states
}

fn upsert_runtime_map_layer_delta(maps: &mut Vec<RuntimeMapDelta>, map_delta: RuntimeMapDelta) {
    if let Some(existing_map) = maps
        .iter_mut()
        .find(|existing_map| existing_map.map_id == map_delta.map_id)
    {
        for layer_override in map_delta.layer_overrides {
            upsert_runtime_layer_override(&mut existing_map.layer_overrides, layer_override);
        }
        existing_map
            .layer_overrides
            .sort_by(|left, right| left.layer_id.cmp(&right.layer_id));
        return;
    }

    maps.push(map_delta);
}

fn upsert_runtime_layer_override(
    layers: &mut Vec<RuntimeLayerOverrideDelta>,
    layer_override: RuntimeLayerOverrideDelta,
) {
    if let Some(existing_layer) = layers
        .iter_mut()
        .find(|existing_layer| existing_layer.layer_id == layer_override.layer_id)
    {
        if layer_override.visible.is_some() {
            existing_layer.visible = layer_override.visible;
        }
        if layer_override.opacity.is_some() {
            existing_layer.opacity = layer_override.opacity;
        }
        return;
    }

    layers.push(layer_override);
}

fn layer_opacity_changed(left: f32, right: f32) -> bool {
    (left - right).abs() > f32::EPSILON
}

fn find_player_spawn(scene: &SceneDocument) -> Option<&SceneEntity> {
    scene.entities.iter().find(|entity| {
        entity
            .components
            .iter()
            .any(|component| matches!(component, SceneComponent::PlayerSpawn(_)))
    })
}

fn find_player_controller(scene: &SceneDocument) -> Option<&SceneEntity> {
    scene.entities.iter().find(|entity| {
        entity
            .components
            .iter()
            .any(|component| matches!(component, SceneComponent::PlayerController(_)))
    })
}

fn player_speed(entity: &SceneEntity) -> f32 {
    entity
        .components
        .iter()
        .find_map(|component| match component {
            SceneComponent::PlayerController(controller) => Some(controller.speed_units_per_second),
            _ => None,
        })
        .unwrap_or(0.0)
}

fn player_interaction_radius(entity: &SceneEntity) -> f32 {
    entity
        .components
        .iter()
        .find_map(|component| match component {
            SceneComponent::PlayerController(controller) => Some(controller.interaction_radius),
            _ => None,
        })
        .unwrap_or(0.0)
}

fn runtime_npc_from_entity(entity: &SceneEntity) -> Option<RuntimeNpc> {
    entity
        .components
        .iter()
        .find_map(|component| match component {
            SceneComponent::NpcBehavior(behavior) => Some(RuntimeNpc {
                entity_id: entity.id.clone(),
                position: entity.position,
                home_position: behavior.home_position.unwrap_or(entity.position),
                behavior: behavior.behavior,
                wander_radius: behavior.wander_radius.unwrap_or(0.0),
                elapsed_seconds: 0.0,
            }),
            _ => None,
        })
}

fn interaction_event_if_near(
    entity: &SceneEntity,
    player_position: ScenePosition,
) -> Option<RuntimeInteractionEvent> {
    entity
        .components
        .iter()
        .find_map(|component| match component {
            SceneComponent::InteractionTrigger(trigger)
                if interaction_shape_contains(
                    player_position,
                    entity.position,
                    trigger.activation.shape,
                ) =>
            {
                Some(RuntimeInteractionEvent {
                    trigger_id: trigger.trigger_id.clone(),
                    prompt_id: trigger.prompt_id.clone(),
                    event_id: trigger.event_id.clone(),
                    target_entity_id: trigger.target_entity_id.clone(),
                })
            }
            _ => None,
        })
}

fn portal_transition_if_overlapping(
    entity: &SceneEntity,
    player_position: ScenePosition,
    from_map_id: &str,
) -> Option<RuntimePortalTransition> {
    entity
        .components
        .iter()
        .find_map(|component| match component {
            SceneComponent::PortalLink(portal) if same_tile(player_position, entity.position) => {
                Some(RuntimePortalTransition {
                    portal_id: portal.portal_id.clone(),
                    from_map_id: from_map_id.to_string(),
                    to_map_id: portal.target_map_id.clone(),
                    spawn: ScenePosition {
                        x: portal.spawn.column as f32,
                        y: portal.spawn.row as f32,
                        z: player_position.z,
                    },
                    facing: portal.facing,
                })
            }
            _ => None,
        })
}

fn grid_point_in_rect(column: u32, row: u32, rect: GridRect) -> bool {
    column >= rect.origin.column
        && column < rect.origin.column + rect.size.columns
        && row >= rect.origin.row
        && row < rect.origin.row + rect.size.rows
}

fn same_tile(left: ScenePosition, right: ScenePosition) -> bool {
    left.x.floor() == right.x.floor() && left.y.floor() == right.y.floor()
}

fn interaction_shape_contains(
    player_position: ScenePosition,
    trigger_position: ScenePosition,
    shape: InteractionTriggerShape,
) -> bool {
    match shape {
        InteractionTriggerShape::Circle { radius } => {
            distance(player_position, trigger_position) <= radius
        }
        InteractionTriggerShape::Rect { width, height } => {
            let half_width = width / 2.0;
            let half_height = height / 2.0;

            player_position.x >= trigger_position.x - half_width
                && player_position.x <= trigger_position.x + half_width
                && player_position.y >= trigger_position.y - half_height
                && player_position.y <= trigger_position.y + half_height
        }
    }
}

fn distance(left: ScenePosition, right: ScenePosition) -> f32 {
    let dx = left.x - right.x;
    let dy = left.y - right.y;

    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod tests {
    use tiles_core::sample_runtime_save_delta;

    use super::*;

    #[test]
    fn runtime_boundary_keeps_editor_out_of_game_loop() {
        let boundary = native_runtime_boundary();

        assert_eq!(boundary.game_loop_owner, "Rust owns the native game loop");
        assert_eq!(
            boundary.editor_role,
            "React edits data and sends commands through Tauri"
        );
        assert!(boundary.systems.contains(&RuntimeSystem::WorldState));
    }

    #[test]
    fn runtime_boundary_serializes_for_editor_status() {
        let json =
            serde_json::to_string(&native_runtime_boundary()).expect("boundary should serialize");

        assert!(json.contains("gameLoopOwner"));
        assert!(json.contains("packagedGameOwner"));
    }

    #[test]
    fn sample_runtime_preview_loads_scene_and_maps() {
        let runtime = RuntimePreview::sample().expect("sample runtime should load");

        assert_eq!(runtime.state().active_map_id, "map.village");
        assert_eq!(runtime.state().player.position.x, 4.0);
        assert_eq!(runtime.state().npcs.len(), 1);
        assert!(runtime
            .state()
            .layer_states
            .iter()
            .any(|state| state.map_id == "map.village" && state.layer_id == "decor"));
    }

    #[test]
    fn player_moves_and_respects_blocking_collision() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        assert!(runtime
            .move_player(RuntimeMoveDirection::East)
            .expect("movement should evaluate"));
        assert_eq!(runtime.state().player.position.x, 5.0);

        runtime.state.player.position = ScenePosition {
            x: 9.0,
            y: 6.0,
            z: 1.0,
        };

        assert!(!runtime
            .move_player(RuntimeMoveDirection::East)
            .expect("movement should evaluate"));
        assert_eq!(runtime.state().player.position.x, 9.0);
    }

    #[test]
    fn npc_bounded_wander_updates_in_runtime_loop() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");
        let start_x = runtime.state().npcs[0].position.x;

        runtime.update_npcs(0.5);

        assert_ne!(runtime.state().npcs[0].position.x, start_x);
    }

    #[test]
    fn interaction_trigger_can_be_activated() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");
        runtime.state.player.position = ScenePosition {
            x: 6.0,
            y: 4.0,
            z: 1.0,
        };

        let event = runtime
            .activate_interaction()
            .expect("nearby interaction should activate");

        assert_eq!(event.trigger_id, "trigger.welcome-sign");
        assert_eq!(runtime.state().interaction_log.len(), 1);
    }

    #[test]
    fn portal_transition_changes_active_map_and_spawn() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");
        runtime.state.player.position = ScenePosition {
            x: 12.0,
            y: 5.0,
            z: 1.0,
        };

        let transition = runtime
            .try_portal_transition()
            .expect("portal should transition");

        assert_eq!(transition.portal_id, "portal.house.front-door");
        assert_eq!(runtime.state().active_map_id, "map.house-interior");
        assert_eq!(runtime.state().player.position.x, 3.0);
        assert_eq!(runtime.state().player.facing, FacingDirection::South);
    }

    #[test]
    fn runtime_layer_action_sets_temporary_opacity_and_can_reset() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        let result = runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "decor".to_string(),
                opacity: 0.25,
                persistence: RuntimeLayerPersistenceMode::Temporary,
            }))
            .expect("layer opacity action should apply");

        assert_eq!(result.action, RuntimeLayerActionKind::SetLayerOpacity);
        assert_eq!(result.previous_state.opacity, 1.0);
        assert_eq!(result.state.opacity, 0.25);
        assert_eq!(
            result.state.persistence,
            RuntimeLayerPersistenceMode::Temporary
        );

        runtime.reset_temporary_layer_state_changes();
        let reset_state = runtime
            .state()
            .layer_states
            .iter()
            .find(|state| state.map_id == "map.village" && state.layer_id == "decor")
            .expect("decor layer state should exist");

        assert_eq!(reset_state.opacity, 1.0);
        assert_eq!(
            reset_state.persistence,
            RuntimeLayerPersistenceMode::Session
        );
    }

    #[test]
    fn runtime_layer_action_sets_session_visibility() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        let result = runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerVisibility(
                SetLayerVisibilityAction {
                    map_id: "map.village".to_string(),
                    layer_id: "overlays".to_string(),
                    visible: false,
                    persistence: RuntimeLayerPersistenceMode::Session,
                },
            ))
            .expect("layer visibility action should apply");

        assert!(result.previous_state.visible);
        assert!(!result.state.visible);
        assert!(!result.persistent_intent_recorded);
        assert!(runtime.state().pending_persistent_layer_changes.is_empty());
    }

    #[test]
    fn runtime_layer_action_records_persistent_intent() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        let result = runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerVisibility(
                SetLayerVisibilityAction {
                    map_id: "map.village".to_string(),
                    layer_id: "lighting".to_string(),
                    visible: false,
                    persistence: RuntimeLayerPersistenceMode::Persistent,
                },
            ))
            .expect("persistent layer action should apply");
        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "lighting".to_string(),
                opacity: 0.4,
                persistence: RuntimeLayerPersistenceMode::Persistent,
            }))
            .expect("persistent opacity action should apply");

        assert!(result.persistent_intent_recorded);
        assert_eq!(runtime.state().pending_persistent_layer_changes.len(), 1);
        assert_eq!(
            runtime.state().pending_persistent_layer_changes[0].visible,
            Some(false)
        );
        assert_eq!(
            runtime.state().pending_persistent_layer_changes[0].opacity,
            Some(0.4)
        );
    }

    #[test]
    fn persistent_layer_actions_write_visibility_and_opacity_save_deltas() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerVisibility(
                SetLayerVisibilityAction {
                    map_id: "map.village".to_string(),
                    layer_id: "lighting".to_string(),
                    visible: false,
                    persistence: RuntimeLayerPersistenceMode::Persistent,
                },
            ))
            .expect("persistent visibility action should apply");
        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "lighting".to_string(),
                opacity: 0.4,
                persistence: RuntimeLayerPersistenceMode::Persistent,
            }))
            .expect("persistent opacity action should apply");
        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "decor".to_string(),
                opacity: 0.25,
                persistence: RuntimeLayerPersistenceMode::Temporary,
            }))
            .expect("temporary opacity action should apply");
        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerVisibility(
                SetLayerVisibilityAction {
                    map_id: "map.village".to_string(),
                    layer_id: "overlays".to_string(),
                    visible: false,
                    persistence: RuntimeLayerPersistenceMode::Session,
                },
            ))
            .expect("session visibility action should apply");

        let mut save = sample_runtime_save_delta();
        save.deltas.maps.clear();
        runtime
            .write_persistent_layer_changes_to_save_delta(&mut save)
            .expect("persistent layer changes should write into save delta");

        assert_eq!(save.deltas.maps.len(), 1);
        let map_delta = &save.deltas.maps[0];
        assert_eq!(map_delta.map_id, "map.village");
        assert_eq!(map_delta.layer_overrides.len(), 1);
        assert_eq!(map_delta.layer_overrides[0].layer_id, "lighting");
        assert_eq!(map_delta.layer_overrides[0].visible, Some(false));
        assert_eq!(map_delta.layer_overrides[0].opacity, Some(0.4));
        save.validate()
            .expect("runtime save delta with layer overrides should validate");
    }

    #[test]
    fn runtime_layer_save_delta_restore_round_trips_persistent_layer_state() {
        let mut source = RuntimePreview::sample().expect("source runtime should load");
        source
            .apply_layer_action(RuntimeLayerAction::SetLayerVisibility(
                SetLayerVisibilityAction {
                    map_id: "map.village".to_string(),
                    layer_id: "lighting".to_string(),
                    visible: false,
                    persistence: RuntimeLayerPersistenceMode::Persistent,
                },
            ))
            .expect("persistent visibility action should apply");
        source
            .apply_layer_action(RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "lighting".to_string(),
                opacity: 0.4,
                persistence: RuntimeLayerPersistenceMode::Persistent,
            }))
            .expect("persistent opacity action should apply");

        let mut save = sample_runtime_save_delta();
        save.deltas.maps.clear();
        source
            .write_persistent_layer_changes_to_save_delta(&mut save)
            .expect("source layer state should write into save delta");

        let mut restored_runtime = RuntimePreview::sample().expect("restored runtime should load");
        let restored = restored_runtime
            .restore_layer_state_from_save_delta(&save)
            .expect("saved layer state should restore");
        let restored_layer = restored_runtime
            .state()
            .layer_states
            .iter()
            .find(|state| state.map_id == "map.village" && state.layer_id == "lighting")
            .expect("lighting layer state should exist");

        assert_eq!(restored, 1);
        assert!(!restored_layer.visible);
        assert_eq!(restored_layer.opacity, 0.4);
        assert_eq!(
            restored_layer.persistence,
            RuntimeLayerPersistenceMode::Persistent
        );

        let mut resaved = sample_runtime_save_delta();
        resaved.deltas.maps.clear();
        restored_runtime
            .write_persistent_layer_changes_to_save_delta(&mut resaved)
            .expect("restored persistent layer state should write back into save delta");

        assert_eq!(
            resaved.deltas.maps[0].layer_overrides[0],
            save.deltas.maps[0].layer_overrides[0]
        );
    }

    #[test]
    fn temporary_and_session_layer_changes_do_not_write_save_deltas() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");
        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerOpacity(SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "decor".to_string(),
                opacity: 0.25,
                persistence: RuntimeLayerPersistenceMode::Temporary,
            }))
            .expect("temporary opacity action should apply");
        runtime
            .apply_layer_action(RuntimeLayerAction::SetLayerVisibility(
                SetLayerVisibilityAction {
                    map_id: "map.village".to_string(),
                    layer_id: "overlays".to_string(),
                    visible: false,
                    persistence: RuntimeLayerPersistenceMode::Session,
                },
            ))
            .expect("session visibility action should apply");

        let mut save = sample_runtime_save_delta();
        save.deltas.maps.clear();
        runtime
            .write_persistent_layer_changes_to_save_delta(&mut save)
            .expect("non-persistent layer changes should not fail save delta writing");

        assert!(save.deltas.maps.is_empty());
    }

    #[test]
    fn sample_roof_entry_layer_actions_demonstrate_tunnel_or_roof_use() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        for action in sample_roof_entry_layer_actions() {
            runtime
                .apply_layer_action(action)
                .expect("sample roof/tunnel layer action should apply");
        }

        let decor = runtime
            .state()
            .layer_states
            .iter()
            .find(|state| state.map_id == "map.village" && state.layer_id == "decor")
            .expect("decor layer state should exist");
        let overlays = runtime
            .state()
            .layer_states
            .iter()
            .find(|state| state.map_id == "map.village" && state.layer_id == "overlays")
            .expect("overlay layer state should exist");

        assert_eq!(decor.opacity, 0.25);
        assert!(!overlays.visible);
    }

    #[test]
    fn runtime_layer_action_rejects_invalid_opacity() {
        let mut runtime = RuntimePreview::sample().expect("sample runtime should load");

        let result = runtime.apply_layer_action(RuntimeLayerAction::SetLayerOpacity(
            SetLayerOpacityAction {
                map_id: "map.village".to_string(),
                layer_id: "decor".to_string(),
                opacity: 1.5,
                persistence: RuntimeLayerPersistenceMode::Temporary,
            },
        ));

        assert!(matches!(
            result,
            Err(RuntimeLayerActionError::InvalidOpacity { opacity }) if opacity == 1.5
        ));
    }
}
