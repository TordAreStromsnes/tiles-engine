use std::{
    collections::{BTreeSet, HashSet},
    fmt, fs, io,
    path::{Path, PathBuf},
    process::Command as ProcessCommand,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tauri_plugin_shell::ShellExt;
use tiles_core::{
    create_project_from_template as create_tiles_project_from_template, hit_test_selection,
    load_project, load_sprite_image_file_metadata, load_sprite_image_metadata,
    project_template_catalog, sample_runtime_save_snapshot, save_project,
    standard_runtime_safety_budget_profile, validate_playtest_snapshot, AssetFileRef,
    AssetFileRole, AssetKind, AssetLicenseMetadata, AssetLicenseStatus, AssetProvenance,
    AssetRegistry, AssetRegistryEntry, AutoTileBrushStroke, AutoTilePaintResult,
    GeneratedStarterAssetFile, MenuSettingsDocument, PlaytestSnapshotDiagnostic,
    PlaytestSnapshotValidationReport, Point2, ProjectHistoryActionKind,
    ProjectHistoryAppendRequest, ProjectHistoryArtifactWrite, ProjectHistoryAuthor,
    ProjectHistoryAuthorKind, ProjectHistoryChangedFile, ProjectHistoryEntry,
    ProjectHistoryEntryStorage, ProjectHistoryEntryStorageKind, ProjectHistoryFileChangeKind,
    ProjectHistoryFileContentKind, ProjectHistoryFileStorageStrategy,
    ProjectHistoryRetentionPolicy, ProjectHistoryStorageAdapter, ProjectHistoryStorageStatus,
    ProjectTemplateCreationRequest, ProjectTemplateMetadata, RuntimeSafetyBudgetUsage,
    RuntimeSavePlatform, RuntimeSaveSnapshot, RuntimeSaveStorageAdapter, SceneDocument,
    SceneEntity, ScenePosition, SceneTransform, SelectionHitTestInput, SelectionHitTestResult,
    SelectionItem, SelectionState, SelectionTarget, SpriteImageMetadata, SpriteRegistryFrame,
    SpriteRegistrySource, SpriteRegistrySourceType, TerrainAutoTileRuleCatalog, TileMap,
    TilesProject, VariableValue, WorldBounds, PROJECT_FORMAT_VERSION,
    SELECTION_STATE_SCHEMA_VERSION,
};
use tiles_core::{PixelRect, ASSETS_DIR, ASSET_REGISTRY_FILE, MANIFEST_FILE};
use tiles_renderer::{
    default_preview_scene, preview_snapshot, Camera2d, MoveGizmo, MoveGizmoAxis, MoveGizmoDrag,
    PreviewLight, PreviewLightFalloff, PreviewLightKind, PreviewLightOccluder,
    PreviewLightOccluderShape, PreviewLightProbe, PreviewLighting, PreviewSnapshot,
    RotateGizmoDrag, RotateScaleGizmo, ScaleGizmoDrag, ScaleGizmoHandle, TransformGizmoHandle,
    TransformGizmoKeyboardModifiers, TransformGizmoPointerPhase, TransformGizmoSnapState,
    TransformGizmoUxState,
};
use tiles_runtime::{
    RuntimeDomainActionEvaluator, RuntimeDomainActionOutput, RuntimeDomainDiagnosticSeverity,
    RuntimeLightOccluderShape, RuntimeLightQueryWorld, RuntimePreview, RuntimeResolvedLight,
};

const NATIVE_PREVIEW_SIDECAR_NAME: &str = "tiles-native-preview";
const NATIVE_PREVIEW_SIDECAR_EXTERNAL_BIN: &str = "binaries/tiles-native-preview";
const PLAYTEST_SNAPSHOT_FILE_NAME: &str = "preview-snapshot.json";
const PLAYTEST_LAUNCH_MARKER_FILE_NAME: &str = "launch-ok.json";
const PLAYTEST_SUCCESSFUL_SNAPSHOT_RETAIN_COUNT: usize = 5;
const PLAYTEST_SAVE_PROJECT_ID: &str = "my-game";
const SCENE_COMPOSER_TILE_SIZE_PX: f32 = 48.0;

#[tauri::command]
fn engine_status() -> tiles_core::EngineStatus {
    tiles_core::engine_status()
}

#[tauri::command]
fn sample_scene() -> SceneDocument {
    tiles_core::sample_village_scene()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SceneValidation {
    valid: bool,
    message: String,
    entity_count: usize,
    map_count: usize,
}

#[tauri::command]
fn validate_scene(scene: SceneDocument) -> SceneValidation {
    match scene.validate() {
        Ok(()) => SceneValidation {
            valid: true,
            message: "Scene data is valid.".to_string(),
            entity_count: scene.entities.len(),
            map_count: scene.map_ids.len(),
        },
        Err(error) => SceneValidation {
            valid: false,
            message: error.to_string(),
            entity_count: scene.entities.len(),
            map_count: scene.map_ids.len(),
        },
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransformGizmoPointerRequest {
    scene: SceneDocument,
    selected_entity_id: Option<String>,
    state: Option<TransformGizmoUxState>,
    drag_session: Option<TransformGizmoDragSession>,
    phase: TransformGizmoPointerPhase,
    pointer_screen: [f32; 2],
    surface_size: [f32; 2],
    snapping: TransformGizmoSnapState,
    keyboard_modifiers: TransformGizmoKeyboardModifiers,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransformGizmoDragSession {
    entity_id: String,
    handle: TransformGizmoHandle,
    start_pointer_screen: [f32; 2],
    start_position: ScenePosition,
    start_transform: SceneTransform,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransformGizmoPointerResult {
    scene: SceneDocument,
    selected_entity_id: Option<String>,
    state: TransformGizmoUxState,
    drag_session: Option<TransformGizmoDragSession>,
    selection_hit: SelectionHitTestResult,
    world_position: [f32; 2],
    status_message: String,
    transform_applied: bool,
}

#[tauri::command]
fn handle_transform_gizmo_pointer_event(
    request: TransformGizmoPointerRequest,
) -> Result<TransformGizmoPointerResult, String> {
    request
        .scene
        .validate()
        .map_err(|error| error.to_string())?;

    let camera = scene_composer_camera(request.surface_size);
    let mut scene = request.scene.clone();
    let selection_state =
        selection_state_from_scene(&request.scene, request.selected_entity_id.as_deref());
    let selection_hit = hit_test_selection(
        &selection_state,
        &camera,
        SelectionHitTestInput {
            pointer_screen: request.pointer_screen,
            surface_size: request.surface_size,
        },
    )
    .map_err(|error| error.to_string())?;

    let selected_entity_id = selected_entity_id_after_pointer_phase(&request, &selection_hit)
        .or_else(|| request.selected_entity_id.clone());
    let selected_entity = selected_entity_id
        .as_ref()
        .and_then(|entity_id| {
            request
                .scene
                .entities
                .iter()
                .find(|entity| &entity.id == entity_id)
        })
        .or_else(|| request.scene.entities.first())
        .ok_or_else(|| "scene does not contain an entity for transform input".to_string())?;
    let selection_id = selected_entity.id.clone();
    let base_state = request
        .state
        .clone()
        .filter(|state| state.selection_id == selection_id)
        .unwrap_or_else(|| TransformGizmoUxState::idle(selection_id.clone()));
    let (move_gizmo, rotate_scale_gizmo) = transform_gizmos_for_entity(selected_entity);
    let update = base_state
        .apply_pointer_event(
            &move_gizmo,
            &rotate_scale_gizmo,
            &camera,
            tiles_renderer::TransformGizmoPointerInput {
                phase: request.phase,
                pointer_screen: request.pointer_screen,
                surface_size: request.surface_size,
                snapping: request.snapping,
                keyboard_modifiers: request.keyboard_modifiers,
            },
        )
        .map_err(|error| error.to_string())?;
    let mut drag_session = request.drag_session.clone();
    let mut status_message = update.status_message;
    let mut transform_applied = false;

    match request.phase {
        TransformGizmoPointerPhase::PointerDown => {
            drag_session = update
                .state
                .active_handle
                .map(|handle| TransformGizmoDragSession {
                    entity_id: selected_entity.id.clone(),
                    handle,
                    start_pointer_screen: request.pointer_screen,
                    start_position: selected_entity.position,
                    start_transform: selected_entity.transform,
                });
        }
        TransformGizmoPointerPhase::Drag | TransformGizmoPointerPhase::PointerUp => {
            if let Some(session) = request.drag_session.as_ref() {
                let edit = apply_transform_gizmo_drag(&mut scene, session, &camera, &request)?;
                transform_applied = true;
                status_message = edit.status_message;
                drag_session = if request.phase == TransformGizmoPointerPhase::PointerUp {
                    None
                } else {
                    Some(session.clone())
                };
            }
        }
        TransformGizmoPointerPhase::Cancel => {
            if let Some(session) = request.drag_session.as_ref() {
                restore_transform_gizmo_drag(&mut scene, session)?;
                transform_applied = true;
                status_message =
                    format!("Transform drag cancelled; restored {}.", session.entity_id);
            }
            drag_session = None;
        }
        TransformGizmoPointerPhase::Hover => {}
    }

    scene.validate().map_err(|error| error.to_string())?;

    Ok(TransformGizmoPointerResult {
        scene,
        selected_entity_id: Some(selected_entity.id.clone()),
        state: update.state,
        drag_session,
        selection_hit,
        world_position: update.hit.world_position,
        status_message,
        transform_applied,
    })
}

fn selected_entity_id_after_pointer_phase(
    request: &TransformGizmoPointerRequest,
    selection_hit: &SelectionHitTestResult,
) -> Option<String> {
    if request.phase != TransformGizmoPointerPhase::PointerDown {
        return None;
    }

    selection_hit
        .primary_hit
        .as_ref()
        .and_then(|hit| match &hit.target {
            SelectionTarget::SceneEntity { entity_id, .. } => Some(entity_id.clone()),
            _ => None,
        })
}

#[derive(Debug, Clone, PartialEq)]
struct TransformGizmoEdit {
    status_message: String,
}

fn apply_transform_gizmo_drag(
    scene: &mut SceneDocument,
    session: &TransformGizmoDragSession,
    camera: &Camera2d,
    request: &TransformGizmoPointerRequest,
) -> Result<TransformGizmoEdit, String> {
    let screen_delta = [
        request.pointer_screen[0] - session.start_pointer_screen[0],
        request.pointer_screen[1] - session.start_pointer_screen[1],
    ];
    let entity = scene
        .entities
        .iter_mut()
        .find(|entity| entity.id == session.entity_id)
        .ok_or_else(|| {
            format!(
                "transform drag target `{}` was not found",
                session.entity_id
            )
        })?;

    match session.handle {
        TransformGizmoHandle::MoveFree
        | TransformGizmoHandle::MoveX
        | TransformGizmoHandle::MoveY => {
            let axis = move_axis_for_transform_handle(
                session.handle,
                request.keyboard_modifiers.axis_lock,
            );
            let start_gizmo = MoveGizmo {
                id: format!("gizmo.{}", session.entity_id),
                selection_id: session.entity_id.clone(),
                position: [session.start_position.x, session.start_position.y],
                axis_length: 1.0,
                handle_size: 0.28,
            };
            let moved = start_gizmo
                .moved_position(
                    camera,
                    MoveGizmoDrag {
                        screen_delta,
                        surface_size: request.surface_size,
                        axis,
                    },
                )
                .map_err(|error| error.to_string())?;
            let mut position = session.start_position;
            position.x = moved[0];
            position.y = moved[1];
            if transform_snap_requested(request.snapping, request.keyboard_modifiers) {
                position.x = snap_to_step(position.x, request.snapping.grid_size);
                position.y = snap_to_step(position.y, request.snapping.grid_size);
            }
            entity.position = position;

            Ok(TransformGizmoEdit {
                status_message: format!(
                    "Applied move to {} at ({:.2}, {:.2}).",
                    entity.name, entity.position.x, entity.position.y
                ),
            })
        }
        TransformGizmoHandle::Rotate => {
            let start_gizmo = rotate_scale_gizmo_for_drag_session(session);
            let delta_radians = start_gizmo
                .rotation_delta_radians(
                    camera,
                    RotateGizmoDrag {
                        start_screen: session.start_pointer_screen,
                        current_screen: request.pointer_screen,
                        surface_size: request.surface_size,
                    },
                )
                .map_err(|error| error.to_string())?;
            let mut rotation_degrees =
                session.start_transform.rotation_degrees + delta_radians.to_degrees();
            if transform_snap_requested(request.snapping, request.keyboard_modifiers) {
                rotation_degrees = snap_to_step(rotation_degrees, request.snapping.angle_degrees);
            }
            entity.transform.rotation_degrees = rotation_degrees;

            Ok(TransformGizmoEdit {
                status_message: format!(
                    "Applied rotation to {} at {:.1} deg.",
                    entity.name, entity.transform.rotation_degrees
                ),
            })
        }
        TransformGizmoHandle::ScaleNorthWest
        | TransformGizmoHandle::ScaleNorthEast
        | TransformGizmoHandle::ScaleSouthEast
        | TransformGizmoHandle::ScaleSouthWest => {
            let start_gizmo = rotate_scale_gizmo_for_drag_session(session);
            let scaled_size = start_gizmo
                .scaled_size(
                    camera,
                    ScaleGizmoDrag {
                        screen_delta,
                        surface_size: request.surface_size,
                        handle: scale_handle_for_transform_handle(session.handle)
                            .ok_or_else(|| "transform handle is not a scale handle".to_string())?,
                    },
                )
                .map_err(|error| error.to_string())?;
            let mut scale = Point2 {
                x: scaled_size[0],
                y: scaled_size[1],
            };
            match request.keyboard_modifiers.axis_lock {
                Some(MoveGizmoAxis::X) => scale.y = session.start_transform.scale.y,
                Some(MoveGizmoAxis::Y) => scale.x = session.start_transform.scale.x,
                Some(MoveGizmoAxis::Free) | None => {}
            }
            if transform_snap_requested(request.snapping, request.keyboard_modifiers) {
                scale.x = snap_to_step(scale.x, request.snapping.grid_size);
                scale.y = snap_to_step(scale.y, request.snapping.grid_size);
            }
            entity.transform.scale = Point2 {
                x: scale.x.max(0.05),
                y: scale.y.max(0.05),
            };

            Ok(TransformGizmoEdit {
                status_message: format!(
                    "Applied scale to {} at {:.2} x {:.2}.",
                    entity.name, entity.transform.scale.x, entity.transform.scale.y
                ),
            })
        }
    }
}

fn restore_transform_gizmo_drag(
    scene: &mut SceneDocument,
    session: &TransformGizmoDragSession,
) -> Result<(), String> {
    let entity = scene
        .entities
        .iter_mut()
        .find(|entity| entity.id == session.entity_id)
        .ok_or_else(|| {
            format!(
                "transform drag target `{}` was not found",
                session.entity_id
            )
        })?;

    entity.position = session.start_position;
    entity.transform = session.start_transform;

    Ok(())
}

fn move_axis_for_transform_handle(
    handle: TransformGizmoHandle,
    axis_lock: Option<MoveGizmoAxis>,
) -> MoveGizmoAxis {
    match handle {
        TransformGizmoHandle::MoveX => MoveGizmoAxis::X,
        TransformGizmoHandle::MoveY => MoveGizmoAxis::Y,
        TransformGizmoHandle::MoveFree => axis_lock.unwrap_or(MoveGizmoAxis::Free),
        _ => MoveGizmoAxis::Free,
    }
}

fn rotate_scale_gizmo_for_drag_session(session: &TransformGizmoDragSession) -> RotateScaleGizmo {
    RotateScaleGizmo {
        id: format!("gizmo.{}", session.entity_id),
        selection_id: session.entity_id.clone(),
        center: [session.start_position.x, session.start_position.y],
        size: [
            session.start_transform.scale.x.max(0.05),
            session.start_transform.scale.y.max(0.05),
        ],
        handle_size: 0.28,
        rotation_handle_offset: 0.72,
    }
}

fn scale_handle_for_transform_handle(handle: TransformGizmoHandle) -> Option<ScaleGizmoHandle> {
    match handle {
        TransformGizmoHandle::ScaleNorthWest => Some(ScaleGizmoHandle::NorthWest),
        TransformGizmoHandle::ScaleNorthEast => Some(ScaleGizmoHandle::NorthEast),
        TransformGizmoHandle::ScaleSouthEast => Some(ScaleGizmoHandle::SouthEast),
        TransformGizmoHandle::ScaleSouthWest => Some(ScaleGizmoHandle::SouthWest),
        _ => None,
    }
}

fn transform_snap_requested(
    snapping: TransformGizmoSnapState,
    keyboard_modifiers: TransformGizmoKeyboardModifiers,
) -> bool {
    snapping.enabled || keyboard_modifiers.snap
}

fn snap_to_step(value: f32, step: f32) -> f32 {
    if !step.is_finite() || step <= 0.0 {
        return value;
    }

    (value / step).round() * step
}

fn selection_state_from_scene(
    scene: &SceneDocument,
    selected_entity_id: Option<&str>,
) -> SelectionState {
    let primary_selection_id = selected_entity_id
        .filter(|entity_id| scene.entities.iter().any(|entity| entity.id == *entity_id))
        .map(str::to_string);

    SelectionState {
        schema_version: SELECTION_STATE_SCHEMA_VERSION,
        id: format!("{}.selection", scene.id),
        primary_selection_id,
        items: scene
            .entities
            .iter()
            .map(|entity| SelectionItem {
                id: entity.id.clone(),
                target: SelectionTarget::SceneEntity {
                    scene_id: scene.id.clone(),
                    entity_id: entity.id.clone(),
                },
                bounds: Some(WorldBounds {
                    x: entity.position.x - entity.transform.scale.x * 0.5,
                    y: entity.position.y - entity.transform.scale.y * 0.5,
                    z: entity.position.z,
                    width: entity.transform.scale.x,
                    height: entity.transform.scale.y,
                }),
            })
            .collect(),
    }
}

fn scene_composer_camera(surface_size: [f32; 2]) -> Camera2d {
    let viewport_size = [
        (surface_size[0] / SCENE_COMPOSER_TILE_SIZE_PX).max(1.0),
        (surface_size[1] / SCENE_COMPOSER_TILE_SIZE_PX).max(1.0),
    ];

    Camera2d {
        position: [viewport_size[0] * 0.5, viewport_size[1] * 0.5],
        viewport_size,
        zoom: 1.0,
    }
}

fn transform_gizmos_for_entity(entity: &SceneEntity) -> (MoveGizmo, RotateScaleGizmo) {
    let position = [entity.position.x, entity.position.y];

    (
        MoveGizmo {
            id: format!("gizmo.{}", entity.id),
            selection_id: entity.id.clone(),
            position,
            axis_length: 1.0,
            handle_size: 0.28,
        },
        RotateScaleGizmo {
            id: format!("gizmo.{}", entity.id),
            selection_id: entity.id.clone(),
            center: position,
            size: [
                entity.transform.scale.x.max(0.05),
                entity.transform.scale.y.max(0.05),
            ],
            handle_size: 0.28,
            rotation_handle_offset: 0.72,
        },
    )
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AutoTileBrushStrokePreview {
    map: TileMap,
    paint: AutoTilePaintResult,
}

#[tauri::command]
fn preview_auto_tile_brush_stroke(
    mut map: TileMap,
    rules: TerrainAutoTileRuleCatalog,
    stroke: AutoTileBrushStroke,
) -> Result<AutoTileBrushStrokePreview, String> {
    let paint = tiles_core::apply_auto_tile_brush_stroke(&mut map, &rules, &stroke)
        .map_err(|error| error.to_string())?;

    Ok(AutoTileBrushStrokePreview { map, paint })
}

#[tauri::command]
fn sample_menu_settings() -> MenuSettingsDocument {
    tiles_core::sample_menu_settings_document()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MenuSettingsValidation {
    valid: bool,
    message: String,
    menu_count: usize,
    action_count: usize,
    setting_count: usize,
}

#[tauri::command]
fn validate_menu_settings(document: MenuSettingsDocument) -> MenuSettingsValidation {
    let menu_count = document.menus.len();
    let action_count = document.actions.len();
    let setting_count = document
        .settings
        .iter()
        .map(|group| group.settings.len())
        .sum();

    match document.validate() {
        Ok(()) => MenuSettingsValidation {
            valid: true,
            message: "Menu settings data is valid.".to_string(),
            menu_count,
            action_count,
            setting_count,
        },
        Err(error) => MenuSettingsValidation {
            valid: false,
            message: error.to_string(),
            menu_count,
            action_count,
            setting_count,
        },
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DesktopProjectTemplateCreateRequest {
    project_root: String,
    project_id: String,
    project_name: String,
    template_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopProjectTemplateCreateResult {
    ok: bool,
    message: String,
    project_root: String,
    project_id: String,
    template_id: String,
    file_count: usize,
    asset_count: usize,
    created_paths: Vec<String>,
    history_path: Option<String>,
}

#[tauri::command]
fn list_project_templates() -> Vec<ProjectTemplateMetadata> {
    project_template_catalog()
}

#[tauri::command]
fn create_project_from_template(
    request: DesktopProjectTemplateCreateRequest,
) -> DesktopProjectTemplateCreateResult {
    match create_project_from_template_on_disk(&request) {
        Ok(result) => result,
        Err(message) => DesktopProjectTemplateCreateResult {
            ok: false,
            message,
            project_root: request.project_root.trim().to_string(),
            project_id: request.project_id.trim().to_string(),
            template_id: request.template_id.trim().to_string(),
            file_count: 0,
            asset_count: 0,
            created_paths: Vec::new(),
            history_path: None,
        },
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpriteAssetImportRequest {
    project_root: String,
    asset_id: String,
    name: String,
    source_path: String,
    target_path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpriteAssetImportResult {
    ok: bool,
    message: String,
    metadata: Option<SpriteImageMetadata>,
    registry_entry: Option<AssetRegistryEntry>,
    copied_path: Option<String>,
    history_path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchSpriteAssetImportRequest {
    project_root: String,
    imports: Vec<BatchSpriteAssetImportItem>,
    #[serde(default)]
    defaults: Option<SpriteAssetImportMetadataDefaults>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpriteAssetImportMetadataDefaults {
    #[serde(default)]
    provenance: Option<AssetProvenance>,
    #[serde(default)]
    license: Option<AssetLicenseMetadata>,
    #[serde(default)]
    license_status: Option<AssetLicenseStatus>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchSpriteAssetImportItem {
    asset_id: Option<String>,
    name: Option<String>,
    source_path: String,
    target_path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchSpriteAssetImportResult {
    ok: bool,
    message: String,
    imported_count: usize,
    failed_count: usize,
    warning_count: usize,
    results: Vec<BatchSpriteAssetImportItemResult>,
    history_path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectHistoryListRequest {
    project_root: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectHistoryListResult {
    ok: bool,
    message: String,
    project_root: String,
    history_path: Option<String>,
    entries: Vec<ProjectHistoryEntrySummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectHistoryEntrySummary {
    id: String,
    created_at_utc: String,
    summary: String,
    action_kind: String,
    storage_kind: String,
    storage_status: String,
    changed_file_count: usize,
    affected_files: Vec<String>,
    restore_available: bool,
    invalid_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProjectHistoryRestoreRequest {
    project_root: String,
    entry_id: String,
    recovery_root: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectHistoryRestoreResult {
    ok: bool,
    message: String,
    entry_id: String,
    recovery_root: Option<String>,
    restored_file_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchSpriteAssetImportItemResult {
    index: usize,
    asset_id: String,
    source_path: String,
    ok: bool,
    message: String,
    warnings: Vec<String>,
    metadata: Option<SpriteImageMetadata>,
    registry_entry: Option<AssetRegistryEntry>,
    copied_path: Option<String>,
}

#[tauri::command]
fn preview_sprite_asset_import(request: SpriteAssetImportRequest) -> SpriteAssetImportResult {
    let project_root = sprite_import_project_root(&request);
    let source_file_path = sprite_import_source_file_path(&project_root, &request.source_path);
    let metadata_result = if Path::new(&request.source_path).is_absolute() {
        load_sprite_image_file_metadata(&request.asset_id, &source_file_path)
    } else {
        load_sprite_image_metadata(&project_root, &request.asset_id, &request.source_path)
    };

    match metadata_result {
        Ok(metadata) => {
            let registry_source = match sprite_import_preview_registry_path(&request) {
                Ok(path) => path,
                Err(message) => {
                    return SpriteAssetImportResult {
                        ok: false,
                        message,
                        metadata: Some(metadata),
                        registry_entry: None,
                        copied_path: None,
                        history_path: None,
                    };
                }
            };
            let registry_entry = sprite_import_registry_entry(
                &request.asset_id,
                &request.name,
                &registry_source,
                &metadata,
                None,
            );
            let registry = AssetRegistry {
                schema_version: PROJECT_FORMAT_VERSION,
                assets: vec![registry_entry.clone()],
            };

            match registry.validate() {
                Ok(()) => SpriteAssetImportResult {
                    ok: true,
                    message: format!(
                        "Sprite asset `{}` is ready to add to the asset registry.",
                        registry_entry.id
                    ),
                    metadata: Some(metadata),
                    registry_entry: Some(registry_entry),
                    copied_path: None,
                    history_path: None,
                },
                Err(error) => SpriteAssetImportResult {
                    ok: false,
                    message: error.to_string(),
                    metadata: Some(metadata),
                    registry_entry: None,
                    copied_path: None,
                    history_path: None,
                },
            }
        }
        Err(error) => SpriteAssetImportResult {
            ok: false,
            message: error.to_string(),
            metadata: None,
            registry_entry: None,
            copied_path: None,
            history_path: None,
        },
    }
}

#[tauri::command]
fn persist_sprite_asset_import(request: SpriteAssetImportRequest) -> SpriteAssetImportResult {
    match persist_sprite_asset_import_to_project(&request) {
        Ok(result) => result,
        Err(message) => SpriteAssetImportResult {
            ok: false,
            message,
            metadata: None,
            registry_entry: None,
            copied_path: None,
            history_path: None,
        },
    }
}

#[tauri::command]
fn persist_batch_sprite_asset_import(
    request: BatchSpriteAssetImportRequest,
) -> BatchSpriteAssetImportResult {
    match persist_batch_sprite_asset_import_to_project(&request) {
        Ok(result) => result,
        Err(message) => BatchSpriteAssetImportResult {
            ok: false,
            message,
            imported_count: 0,
            failed_count: request.imports.len(),
            warning_count: 0,
            results: Vec::new(),
            history_path: None,
        },
    }
}

#[tauri::command]
fn list_project_history(request: ProjectHistoryListRequest) -> ProjectHistoryListResult {
    match list_project_history_entries(&request) {
        Ok(result) => result,
        Err(message) => ProjectHistoryListResult {
            ok: false,
            message,
            project_root: request.project_root.trim().to_string(),
            history_path: None,
            entries: Vec::new(),
        },
    }
}

#[tauri::command]
fn restore_project_history_entry(
    request: ProjectHistoryRestoreRequest,
) -> ProjectHistoryRestoreResult {
    match restore_project_history_entry_as_copy(&request) {
        Ok(result) => result,
        Err(message) => ProjectHistoryRestoreResult {
            ok: false,
            message,
            entry_id: request.entry_id.trim().to_string(),
            recovery_root: None,
            restored_file_count: 0,
        },
    }
}

fn persist_batch_sprite_asset_import_to_project(
    request: &BatchSpriteAssetImportRequest,
) -> Result<BatchSpriteAssetImportResult, String> {
    if request.imports.is_empty() {
        return Ok(BatchSpriteAssetImportResult {
            ok: false,
            message: "No sprite assets were provided for batch import.".to_string(),
            imported_count: 0,
            failed_count: 0,
            warning_count: 0,
            results: Vec::new(),
            history_path: None,
        });
    }

    let project_root = sprite_import_project_root_from_value(&request.project_root);
    let project = load_project(&project_root).map_err(|error| {
        format!(
            "Cannot import sprite batch because project files could not be loaded from {}: {error}",
            project_root.display()
        )
    })?;
    let before_registry_bytes =
        fs::read(project_root.join(ASSET_REGISTRY_FILE)).map_err(|error| {
            format!(
                "Cannot record sprite batch history because `{}` could not be read before import: {error}",
                ASSET_REGISTRY_FILE
            )
        })?;
    let project_id = project.manifest.project.id.clone();
    let mut reserved_asset_ids: HashSet<String> = project
        .asset_registry
        .assets
        .iter()
        .map(|asset| asset.id.clone())
        .collect();
    let mut results = Vec::with_capacity(request.imports.len());

    for (index, item) in request.imports.iter().enumerate() {
        let import_request =
            sprite_batch_item_import_request(&request.project_root, item, &mut reserved_asset_ids);
        let asset_id = import_request.asset_id.clone();
        let source_path = import_request.source_path.clone();
        let result = persist_sprite_asset_import_to_project_with_history(
            &import_request,
            false,
            request.defaults.as_ref(),
        )
        .unwrap_or_else(|message| SpriteAssetImportResult {
            ok: false,
            message,
            metadata: None,
            registry_entry: None,
            copied_path: None,
            history_path: None,
        });
        let warnings = sprite_import_result_warnings(&result);

        if let Some(entry) = &result.registry_entry {
            reserved_asset_ids.insert(entry.id.clone());
        }

        results.push(BatchSpriteAssetImportItemResult {
            index,
            asset_id,
            source_path,
            ok: result.ok,
            message: result.message,
            warnings,
            metadata: result.metadata,
            registry_entry: result.registry_entry,
            copied_path: result.copied_path,
        });
    }

    let imported_count = results.iter().filter(|result| result.ok).count();
    let failed_count = results.len() - imported_count;
    let warning_count = results
        .iter()
        .map(|result| result.warnings.len())
        .sum::<usize>();
    let ok = failed_count == 0;
    let mut message = if ok {
        format!("Imported {imported_count} sprite assets into the project registry.")
    } else {
        format!(
            "Imported {imported_count} sprite assets; {failed_count} sprite assets need attention."
        )
    };
    let history_path = if imported_count > 0 {
        match record_batch_sprite_import_history(
            &project_root,
            &project_id,
            &before_registry_bytes,
            &results,
        ) {
            Ok(path) => Some(path),
            Err(error) => {
                message.push_str(&format!(" History warning: {error}"));
                None
            }
        }
    } else {
        None
    };

    Ok(BatchSpriteAssetImportResult {
        ok,
        message,
        imported_count,
        failed_count,
        warning_count,
        results,
        history_path,
    })
}

fn persist_sprite_asset_import_to_project(
    request: &SpriteAssetImportRequest,
) -> Result<SpriteAssetImportResult, String> {
    persist_sprite_asset_import_to_project_with_history(request, true, None)
}

fn persist_sprite_asset_import_to_project_with_history(
    request: &SpriteAssetImportRequest,
    record_history: bool,
    metadata_defaults: Option<&SpriteAssetImportMetadataDefaults>,
) -> Result<SpriteAssetImportResult, String> {
    let project_root = sprite_import_project_root(request);
    let mut project = load_project(&project_root).map_err(|error| {
        format!(
            "Cannot import sprite because project files could not be loaded from {}: {error}",
            project_root.display()
        )
    })?;
    let before_registry_bytes =
        fs::read(project_root.join(ASSET_REGISTRY_FILE)).map_err(|error| {
            format!(
                "Cannot record sprite import history because `{}` could not be read before import: {error}",
                ASSET_REGISTRY_FILE
            )
        })?;

    if project
        .asset_registry
        .assets
        .iter()
        .any(|asset| asset.id == request.asset_id)
    {
        return Err(format!(
            "Asset id `{}` already exists in the project registry.",
            request.asset_id
        ));
    }

    let source_file_path = sprite_import_source_file_path(&project_root, &request.source_path);
    load_sprite_image_file_metadata(&request.asset_id, &source_file_path)
        .map_err(|error| error.to_string())?;

    let source_bytes = fs::read(&source_file_path).map_err(|error| {
        format!(
            "Failed to read sprite image file `{}`: {error}",
            source_file_path.display()
        )
    })?;
    let target_path = sprite_import_target_path(request)?;
    validate_sprite_import_target_path(&target_path)?;
    let destination_path = project_root.join(&target_path);
    let same_file = source_file_path == destination_path
        || source_file_path
            .canonicalize()
            .ok()
            .zip(destination_path.canonicalize().ok())
            .is_some_and(|(source, destination)| source == destination);

    if destination_path.exists() && !same_file {
        return Err(format!(
            "Target sprite asset file `{}` already exists. Choose a different target path.",
            target_path
        ));
    }

    if !same_file {
        if let Some(parent) = destination_path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "Failed to create sprite asset folder `{}`: {error}",
                    parent.display()
                )
            })?;
        }

        fs::write(&destination_path, &source_bytes).map_err(|error| {
            format!(
                "Failed to copy sprite image to `{}`: {error}",
                destination_path.display()
            )
        })?;
    }

    let metadata = load_sprite_image_metadata(&project_root, &request.asset_id, &target_path)
        .map_err(|error| error.to_string())?;
    let mut registry_entry = sprite_import_registry_entry(
        &request.asset_id,
        &request.name,
        &target_path,
        &metadata,
        Some(content_hash_for_bytes(&source_bytes)),
    );
    apply_sprite_import_metadata_defaults(&mut registry_entry, metadata_defaults);

    project.asset_registry.assets.push(registry_entry.clone());
    project
        .asset_registry
        .validate()
        .map_err(|error| error.to_string())?;
    save_project(&project, &project_root).map_err(|error| error.to_string())?;
    let history_path = if record_history {
        Some(record_sprite_import_history(
            &project_root,
            &project.manifest.project.id,
            &before_registry_bytes,
            &target_path,
            &source_bytes,
            &registry_entry,
            !same_file,
        )?)
    } else {
        None
    };

    Ok(SpriteAssetImportResult {
        ok: true,
        message: format!(
            "Sprite asset `{}` was copied to `{}` and saved in the project registry.",
            registry_entry.id, target_path
        ),
        metadata: Some(metadata),
        registry_entry: Some(registry_entry),
        copied_path: Some(target_path),
        history_path,
    })
}

fn create_project_from_template_on_disk(
    request: &DesktopProjectTemplateCreateRequest,
) -> Result<DesktopProjectTemplateCreateResult, String> {
    let project_root = project_template_root_from_value(&request.project_root)?;
    ensure_new_project_root(&project_root)?;

    let generated = create_tiles_project_from_template(&ProjectTemplateCreationRequest {
        project_id: request.project_id.trim().to_string(),
        project_name: request.project_name.trim().to_string(),
        template_id: request.template_id.trim().to_string(),
    })
    .map_err(|error| error.to_string())?;

    create_project_template_folders(&project_root, &generated.project)?;
    let created_paths = write_project_template_files(&project_root, &generated.files)?;
    let mut message = format!(
        "Created `{}` from `{}` with {} editable project files.",
        generated.project.manifest.project.name,
        generated.template.name,
        created_paths.len()
    );
    let history_path = match record_project_template_history(&project_root, &generated) {
        Ok(path) => Some(path),
        Err(error) => {
            message.push_str(&format!(" History warning: {error}"));
            None
        }
    };

    Ok(DesktopProjectTemplateCreateResult {
        ok: true,
        message,
        project_root: project_root.display().to_string(),
        project_id: generated.project.manifest.project.id,
        template_id: generated.template.id,
        file_count: created_paths.len(),
        asset_count: generated.project.asset_registry.assets.len(),
        created_paths,
        history_path,
    })
}

fn project_template_root_from_value(project_root: &str) -> Result<PathBuf, String> {
    let trimmed = project_root.trim();
    if trimmed.is_empty() {
        Err("Project root is required before creating a local project.".to_string())
    } else {
        Ok(PathBuf::from(trimmed))
    }
}

fn ensure_new_project_root(project_root: &Path) -> Result<(), String> {
    if project_root.exists() {
        let mut entries = fs::read_dir(project_root).map_err(|error| {
            format!(
                "Failed to inspect project root `{}`: {error}",
                project_root.display()
            )
        })?;

        if entries
            .next()
            .transpose()
            .map_err(|error| {
                format!(
                    "Failed to inspect project root `{}`: {error}",
                    project_root.display()
                )
            })?
            .is_some()
        {
            return Err(format!(
                "Project root `{}` already contains files. Choose an empty folder.",
                project_root.display()
            ));
        }
    }

    Ok(())
}

fn create_project_template_folders(
    project_root: &Path,
    project: &TilesProject,
) -> Result<(), String> {
    fs::create_dir_all(project_root).map_err(|error| {
        format!(
            "Failed to create project root `{}`: {error}",
            project_root.display()
        )
    })?;

    for folder in [
        project.manifest.folders.assets.as_str(),
        project.manifest.folders.maps.as_str(),
        project.manifest.folders.scenes.as_str(),
        project.manifest.folders.rules.as_str(),
        project.manifest.folders.exports.as_str(),
    ] {
        validate_project_relative_path(folder)?;
        let folder_path = project_root.join(folder);
        fs::create_dir_all(&folder_path).map_err(|error| {
            format!(
                "Failed to create project folder `{}`: {error}",
                folder_path.display()
            )
        })?;
    }

    Ok(())
}

fn write_project_template_files(
    project_root: &Path,
    files: &[GeneratedStarterAssetFile],
) -> Result<Vec<String>, String> {
    let mut created_paths = Vec::with_capacity(files.len());

    for file in files {
        validate_project_relative_path(&file.path)?;
        let path = project_root.join(&file.path);

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "Failed to create project file folder `{}`: {error}",
                    parent.display()
                )
            })?;
        }

        fs::write(&path, &file.bytes).map_err(|error| {
            format!("Failed to write project file `{}`: {error}", path.display())
        })?;
        created_paths.push(file.path.clone());
    }

    Ok(created_paths)
}

fn validate_project_relative_path(path: &str) -> Result<(), String> {
    let path = path.trim();
    if path.is_empty() {
        return Err("Project template paths must not be empty.".to_string());
    }

    let path_buf = PathBuf::from(path);
    if path_buf.is_absolute() {
        return Err(format!(
            "Project template path `{path}` must be relative to the project root."
        ));
    }

    for component in path_buf.components() {
        if matches!(
            component,
            std::path::Component::ParentDir
                | std::path::Component::RootDir
                | std::path::Component::Prefix(_)
        ) {
            return Err(format!(
                "Project template path `{path}` must not escape the project root."
            ));
        }
    }

    Ok(())
}

fn list_project_history_entries(
    request: &ProjectHistoryListRequest,
) -> Result<ProjectHistoryListResult, String> {
    let project_root = project_template_root_from_value(&request.project_root)?;
    let project = load_project(&project_root).map_err(|error| {
        format!(
            "Cannot list project history because project files could not be loaded from {}: {error}",
            project_root.display()
        )
    })?;
    let project_id = &project.manifest.project.id;
    let adapter = desktop_project_history_adapter(&project_root, project_id)?;
    let document = adapter.read_document().map_err(|error| error.to_string())?;

    let Some(document) = document else {
        return Ok(ProjectHistoryListResult {
            ok: true,
            message: "No local project history exists yet.".to_string(),
            project_root: project_root.display().to_string(),
            history_path: Some(adapter.document_path().display().to_string()),
            entries: Vec::new(),
        });
    };

    let mut entries = document
        .entries
        .iter()
        .map(project_history_entry_summary)
        .collect::<Vec<_>>();
    entries.reverse();

    Ok(ProjectHistoryListResult {
        ok: true,
        message: format!("Loaded {} project history entrie(s).", entries.len()),
        project_root: project_root.display().to_string(),
        history_path: Some(adapter.document_path().display().to_string()),
        entries,
    })
}

fn restore_project_history_entry_as_copy(
    request: &ProjectHistoryRestoreRequest,
) -> Result<ProjectHistoryRestoreResult, String> {
    let project_root = project_template_root_from_value(&request.project_root)?;
    let project = load_project(&project_root).map_err(|error| {
        format!(
            "Cannot restore project history because project files could not be loaded from {}: {error}",
            project_root.display()
        )
    })?;
    let project_id = &project.manifest.project.id;
    let adapter = desktop_project_history_adapter(&project_root, project_id)?;
    let document = adapter.read_document().map_err(|error| error.to_string())?;
    let Some(document) = document else {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: "No local project history exists yet.".to_string(),
            entry_id: request.entry_id.clone(),
            recovery_root: None,
            restored_file_count: 0,
        });
    };
    let entry_id = request.entry_id.trim();
    let Some(entry) = document.entries.iter().find(|entry| entry.id == entry_id) else {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: format!("History entry `{entry_id}` was not found."),
            entry_id: entry_id.to_string(),
            recovery_root: None,
            restored_file_count: 0,
        });
    };

    if entry.storage.status == ProjectHistoryStorageStatus::Pruned {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: format!("History entry `{entry_id}` has been pruned by retention."),
            entry_id: entry_id.to_string(),
            recovery_root: None,
            restored_file_count: 0,
        });
    }

    if entry.storage.kind != ProjectHistoryEntryStorageKind::FullSnapshot {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: "Only retained full-snapshot history entries can be restored as copies in this slice.".to_string(),
            entry_id: entry_id.to_string(),
            recovery_root: None,
            restored_file_count: 0,
        });
    }

    let Some(snapshot_path) = entry.storage.snapshot_path.as_deref() else {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: format!("History entry `{entry_id}` is missing its snapshot path."),
            entry_id: entry_id.to_string(),
            recovery_root: None,
            restored_file_count: 0,
        });
    };
    let snapshot_root = adapter.root().join(snapshot_path);
    if !snapshot_root.is_dir() {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: format!(
                "History snapshot `{}` is missing or no longer readable.",
                snapshot_root.display()
            ),
            entry_id: entry_id.to_string(),
            recovery_root: None,
            restored_file_count: 0,
        });
    }

    let recovery_root = project_history_recovery_root(&project_root, entry_id, request)?;
    if recovery_root == project_root {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: "Recovery root must be separate from the current project root.".to_string(),
            entry_id: entry_id.to_string(),
            recovery_root: Some(recovery_root.display().to_string()),
            restored_file_count: 0,
        });
    }
    if recovery_root.exists() && directory_has_entries(&recovery_root)? {
        return Ok(ProjectHistoryRestoreResult {
            ok: false,
            message: format!(
                "Recovery root `{}` already contains files.",
                recovery_root.display()
            ),
            entry_id: entry_id.to_string(),
            recovery_root: Some(recovery_root.display().to_string()),
            restored_file_count: 0,
        });
    }

    let restored_file_count = copy_directory_contents(&snapshot_root, &recovery_root)?;
    load_project(&recovery_root).map_err(|error| {
        format!(
            "Recovery copy was written to `{}`, but it did not load as a project: {error}",
            recovery_root.display()
        )
    })?;

    Ok(ProjectHistoryRestoreResult {
        ok: true,
        message: format!(
            "Restored history entry `{entry_id}` as a recovery copy at `{}`.",
            recovery_root.display()
        ),
        entry_id: entry_id.to_string(),
        recovery_root: Some(recovery_root.display().to_string()),
        restored_file_count,
    })
}

fn project_history_entry_summary(entry: &ProjectHistoryEntry) -> ProjectHistoryEntrySummary {
    let restore_available = entry.storage.kind == ProjectHistoryEntryStorageKind::FullSnapshot
        && entry.storage.status == ProjectHistoryStorageStatus::Retained
        && entry.storage.snapshot_path.is_some();
    let invalid_reason = if entry.storage.status == ProjectHistoryStorageStatus::Pruned {
        Some("History storage was pruned by retention.".to_string())
    } else if entry.storage.kind != ProjectHistoryEntryStorageKind::FullSnapshot {
        Some("Delta-only entries need a later replay restore implementation.".to_string())
    } else if entry.storage.snapshot_path.is_none() {
        Some("Snapshot path is missing.".to_string())
    } else {
        None
    };

    ProjectHistoryEntrySummary {
        id: entry.id.clone(),
        created_at_utc: entry.created_at_utc.clone(),
        summary: entry.summary.clone(),
        action_kind: serialized_enum_string(&entry.action_kind),
        storage_kind: serialized_enum_string(&entry.storage.kind),
        storage_status: serialized_enum_string(&entry.storage.status),
        changed_file_count: entry.changed_files.len(),
        affected_files: entry
            .changed_files
            .iter()
            .map(|file| file.path.clone())
            .collect(),
        restore_available,
        invalid_reason,
    }
}

fn project_history_recovery_root(
    project_root: &Path,
    entry_id: &str,
    request: &ProjectHistoryRestoreRequest,
) -> Result<PathBuf, String> {
    if let Some(recovery_root) = request
        .recovery_root
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Ok(PathBuf::from(recovery_root));
    }

    let parent = project_root.parent().unwrap_or_else(|| Path::new("."));
    let project_name = project_root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("tiles-project");
    let short_entry = safe_history_id_component(entry_id)
        .chars()
        .take(42)
        .collect::<String>();

    Ok(parent.join(format!("{project_name}.recovery-{short_entry}")))
}

fn directory_has_entries(path: &Path) -> Result<bool, String> {
    fs::read_dir(path)
        .map_err(|error| format!("Failed to inspect directory `{}`: {error}", path.display()))?
        .next()
        .transpose()
        .map_err(|error| format!("Failed to inspect directory `{}`: {error}", path.display()))
        .map(|entry| entry.is_some())
}

fn copy_directory_contents(source: &Path, destination: &Path) -> Result<usize, String> {
    fs::create_dir_all(destination).map_err(|error| {
        format!(
            "Failed to create recovery folder `{}`: {error}",
            destination.display()
        )
    })?;

    let mut copied_files = 0;
    for entry in fs::read_dir(source).map_err(|error| {
        format!(
            "Failed to read history snapshot `{}`: {error}",
            source.display()
        )
    })? {
        let entry = entry.map_err(|error| {
            format!(
                "Failed to read history snapshot `{}`: {error}",
                source.display()
            )
        })?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());

        if source_path.is_dir() {
            copied_files += copy_directory_contents(&source_path, &destination_path)?;
        } else {
            if let Some(parent) = destination_path.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    format!(
                        "Failed to create recovery folder `{}`: {error}",
                        parent.display()
                    )
                })?;
            }
            fs::copy(&source_path, &destination_path).map_err(|error| {
                format!(
                    "Failed to copy `{}` to `{}`: {error}",
                    source_path.display(),
                    destination_path.display()
                )
            })?;
            copied_files += 1;
        }
    }

    Ok(copied_files)
}

fn serialized_enum_string<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_else(|| "unknown".to_string())
}

fn record_project_template_history(
    project_root: &Path,
    generated: &tiles_core::GeneratedProjectTemplate,
) -> Result<String, String> {
    let project_id = &generated.project.manifest.project.id;
    let timestamp = history_timestamp();
    let entry_id = history_entry_id("project-created", project_id, &generated.template.id);
    let snapshot_path = format!("snapshots/{entry_id}");
    let mut artifacts = Vec::new();
    let mut changed_files = Vec::with_capacity(generated.files.len());
    let project_content_hash = project_content_hash_for_file_hashes(
        generated
            .files
            .iter()
            .map(|file| (file.path.as_str(), file.content_hash.as_str())),
    );

    for file in &generated.files {
        let after_storage_path = format!("{snapshot_path}/{}", file.path.replace('\\', "/"));
        artifacts.push(ProjectHistoryArtifactWrite {
            path: after_storage_path.clone(),
            bytes: file.bytes.clone(),
        });
        changed_files.push(ProjectHistoryChangedFile {
            path: file.path.clone(),
            change_kind: ProjectHistoryFileChangeKind::Added,
            content_kind: history_content_kind_for_path(&file.path),
            storage_strategy: ProjectHistoryFileStorageStrategy::SnapshotCopy,
            previous_path: None,
            before_hash: None,
            after_hash: Some(file.content_hash.clone()),
            before_storage_path: None,
            after_storage_path: Some(after_storage_path),
            diff_path: None,
        });
    }

    let entry = ProjectHistoryEntry {
        id: entry_id,
        created_at_utc: timestamp,
        summary: format!("Created project from template {}", generated.template.name),
        author: history_author(
            ProjectHistoryAuthorKind::User,
            "local-user",
            "Local Creator",
        ),
        action_kind: ProjectHistoryActionKind::ProjectCreated,
        project_content_hash_before: "fnv1a64:empty-project".to_string(),
        project_content_hash_after: project_content_hash.clone(),
        storage: ProjectHistoryEntryStorage {
            kind: ProjectHistoryEntryStorageKind::FullSnapshot,
            status: ProjectHistoryStorageStatus::Retained,
            snapshot_path: Some(snapshot_path),
            delta_path: None,
        },
        changed_files,
        tags: vec!["boundary".to_string(), "snapshot".to_string()],
    };

    append_desktop_project_history(
        project_root,
        project_id,
        project_content_hash,
        entry,
        artifacts,
    )
}

fn record_sprite_import_history(
    project_root: &Path,
    project_id: &str,
    before_registry_bytes: &[u8],
    target_path: &str,
    source_bytes: &[u8],
    registry_entry: &AssetRegistryEntry,
    copied_asset_file: bool,
) -> Result<String, String> {
    let after_registry_bytes = fs::read(project_root.join(ASSET_REGISTRY_FILE)).map_err(|error| {
        format!(
            "Cannot record sprite import history because `{}` could not be read after import: {error}",
            ASSET_REGISTRY_FILE
        )
    })?;
    let before_registry_hash = content_hash_for_bytes(before_registry_bytes);
    let after_registry_hash = content_hash_for_bytes(&after_registry_bytes);
    let source_hash = content_hash_for_bytes(source_bytes);
    let project_content_hash_before = project_content_hash_for_file_hashes([(
        ASSET_REGISTRY_FILE,
        before_registry_hash.as_str(),
    )]);
    let project_content_hash_after = project_content_hash_for_file_hashes([
        (ASSET_REGISTRY_FILE, after_registry_hash.as_str()),
        (target_path, source_hash.as_str()),
    ]);
    let timestamp = history_timestamp();
    let entry_id = history_entry_id("sprite-import", project_id, &registry_entry.id);
    let delta_path = format!("deltas/{entry_id}.json");
    let mut artifacts = Vec::new();
    let mut changed_files = vec![ProjectHistoryChangedFile {
        path: ASSET_REGISTRY_FILE.to_string(),
        change_kind: ProjectHistoryFileChangeKind::Modified,
        content_kind: ProjectHistoryFileContentKind::Json,
        storage_strategy: ProjectHistoryFileStorageStrategy::StructuredDelta,
        previous_path: None,
        before_hash: Some(before_registry_hash),
        after_hash: Some(after_registry_hash),
        before_storage_path: None,
        after_storage_path: None,
        diff_path: Some(delta_path.clone()),
    }];

    if copied_asset_file {
        let blob_path = format!("blobs/{entry_id}/{}", target_path.replace('\\', "/"));
        artifacts.push(ProjectHistoryArtifactWrite {
            path: blob_path.clone(),
            bytes: source_bytes.to_vec(),
        });
        changed_files.push(ProjectHistoryChangedFile {
            path: target_path.to_string(),
            change_kind: ProjectHistoryFileChangeKind::Added,
            content_kind: ProjectHistoryFileContentKind::Png,
            storage_strategy: ProjectHistoryFileStorageStrategy::SnapshotCopy,
            previous_path: None,
            before_hash: None,
            after_hash: Some(source_hash),
            before_storage_path: None,
            after_storage_path: Some(blob_path),
            diff_path: None,
        });
    }

    artifacts.push(ProjectHistoryArtifactWrite {
        path: delta_path.clone(),
        bytes: history_delta_bytes("spriteImport", &changed_files)?,
    });

    let entry = ProjectHistoryEntry {
        id: entry_id,
        created_at_utc: timestamp,
        summary: format!("Imported sprite asset {}", registry_entry.id),
        author: history_author(
            ProjectHistoryAuthorKind::User,
            "local-user",
            "Local Creator",
        ),
        action_kind: ProjectHistoryActionKind::Import,
        project_content_hash_before,
        project_content_hash_after: project_content_hash_after.clone(),
        storage: ProjectHistoryEntryStorage {
            kind: ProjectHistoryEntryStorageKind::Delta,
            status: ProjectHistoryStorageStatus::Retained,
            snapshot_path: None,
            delta_path: Some(delta_path),
        },
        changed_files,
        tags: vec!["sprite-import".to_string(), "png-copy".to_string()],
    };

    append_desktop_project_history(
        project_root,
        project_id,
        project_content_hash_after,
        entry,
        artifacts,
    )
}

fn record_batch_sprite_import_history(
    project_root: &Path,
    project_id: &str,
    before_registry_bytes: &[u8],
    results: &[BatchSpriteAssetImportItemResult],
) -> Result<String, String> {
    let after_registry_bytes = fs::read(project_root.join(ASSET_REGISTRY_FILE)).map_err(|error| {
        format!(
            "Cannot record sprite batch history because `{}` could not be read after import: {error}",
            ASSET_REGISTRY_FILE
        )
    })?;
    let imported = results
        .iter()
        .filter(|result| result.ok)
        .collect::<Vec<_>>();
    let before_registry_hash = content_hash_for_bytes(before_registry_bytes);
    let after_registry_hash = content_hash_for_bytes(&after_registry_bytes);
    let timestamp = history_timestamp();
    let entry_id = history_entry_id(
        "sprite-batch-import",
        project_id,
        &imported.len().to_string(),
    );
    let delta_path = format!("deltas/{entry_id}.json");
    let mut file_hashes = vec![(ASSET_REGISTRY_FILE.to_string(), after_registry_hash.clone())];
    let mut artifacts = Vec::new();
    let mut changed_files = vec![ProjectHistoryChangedFile {
        path: ASSET_REGISTRY_FILE.to_string(),
        change_kind: ProjectHistoryFileChangeKind::Modified,
        content_kind: ProjectHistoryFileContentKind::Json,
        storage_strategy: ProjectHistoryFileStorageStrategy::StructuredDelta,
        previous_path: None,
        before_hash: Some(before_registry_hash.clone()),
        after_hash: Some(after_registry_hash),
        before_storage_path: None,
        after_storage_path: None,
        diff_path: Some(delta_path.clone()),
    }];

    for result in &imported {
        let Some(copied_path) = &result.copied_path else {
            continue;
        };
        let bytes = fs::read(project_root.join(copied_path)).map_err(|error| {
            format!(
                "Cannot record sprite batch history because `{copied_path}` could not be read: {error}"
            )
        })?;
        let hash = content_hash_for_bytes(&bytes);
        let blob_path = format!("blobs/{entry_id}/{}", copied_path.replace('\\', "/"));

        file_hashes.push((copied_path.clone(), hash.clone()));
        artifacts.push(ProjectHistoryArtifactWrite {
            path: blob_path.clone(),
            bytes,
        });
        changed_files.push(ProjectHistoryChangedFile {
            path: copied_path.clone(),
            change_kind: ProjectHistoryFileChangeKind::Added,
            content_kind: ProjectHistoryFileContentKind::Png,
            storage_strategy: ProjectHistoryFileStorageStrategy::SnapshotCopy,
            previous_path: None,
            before_hash: None,
            after_hash: Some(hash),
            before_storage_path: None,
            after_storage_path: Some(blob_path),
            diff_path: None,
        });
    }

    artifacts.push(ProjectHistoryArtifactWrite {
        path: delta_path.clone(),
        bytes: history_delta_bytes("spriteBatchImport", &changed_files)?,
    });

    let project_content_hash_before = project_content_hash_for_file_hashes([(
        ASSET_REGISTRY_FILE,
        before_registry_hash.as_str(),
    )]);
    let project_content_hash_after = project_content_hash_for_file_hashes(
        file_hashes
            .iter()
            .map(|(path, hash)| (path.as_str(), hash.as_str())),
    );
    let entry = ProjectHistoryEntry {
        id: entry_id,
        created_at_utc: timestamp,
        summary: format!("Imported {} sprite assets", imported.len()),
        author: history_author(
            ProjectHistoryAuthorKind::User,
            "local-user",
            "Local Creator",
        ),
        action_kind: ProjectHistoryActionKind::Import,
        project_content_hash_before,
        project_content_hash_after: project_content_hash_after.clone(),
        storage: ProjectHistoryEntryStorage {
            kind: ProjectHistoryEntryStorageKind::Delta,
            status: ProjectHistoryStorageStatus::Retained,
            snapshot_path: None,
            delta_path: Some(delta_path),
        },
        changed_files,
        tags: vec!["sprite-import".to_string(), "batch".to_string()],
    };

    append_desktop_project_history(
        project_root,
        project_id,
        project_content_hash_after,
        entry,
        artifacts,
    )
}

fn append_desktop_project_history(
    project_root: &Path,
    project_id: &str,
    project_content_hash: String,
    entry: ProjectHistoryEntry,
    artifacts: Vec<ProjectHistoryArtifactWrite>,
) -> Result<String, String> {
    let adapter = desktop_project_history_adapter(project_root, project_id)?;
    let document = adapter
        .append_entry(ProjectHistoryAppendRequest {
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            project_id: project_id.to_string(),
            project_content_hash,
            retention: desktop_project_history_retention(),
            entry,
            artifacts,
        })
        .map_err(|error| error.to_string())?;

    document
        .validate()
        .map_err(|error| format!("Recorded project history is invalid: {error}"))?;

    Ok(adapter.document_path().display().to_string())
}

fn desktop_project_history_adapter(
    project_root: &Path,
    project_id: &str,
) -> Result<ProjectHistoryStorageAdapter, String> {
    #[cfg(test)]
    {
        let project_root_hash =
            content_hash_for_bytes(project_root.display().to_string().as_bytes())
                .replace("fnv1a64:", "");
        Ok(ProjectHistoryStorageAdapter::for_root(
            std::env::temp_dir()
                .join("tiles-engine-project-history-tests")
                .join(std::process::id().to_string())
                .join(safe_history_id_component(project_id))
                .join(project_root_hash),
        ))
    }

    #[cfg(not(test))]
    {
        let _ = project_root;
        ProjectHistoryStorageAdapter::local_app_managed(project_id)
            .map_err(|error| error.to_string())
    }
}

fn desktop_project_history_retention() -> ProjectHistoryRetentionPolicy {
    ProjectHistoryRetentionPolicy {
        keep_last_actions: 200,
        keep_hourly_snapshots_for_hours: 48,
        keep_daily_snapshots_for_days: 30,
        max_storage_megabytes: 2048,
    }
}

fn history_author(
    kind: ProjectHistoryAuthorKind,
    id: &str,
    display_name: &str,
) -> ProjectHistoryAuthor {
    ProjectHistoryAuthor {
        kind,
        id: Some(id.to_string()),
        display_name: Some(display_name.to_string()),
    }
}

fn history_timestamp() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();

    format!("unix-nanos:{nanos}")
}

fn history_entry_id(action: &str, project_id: &str, suffix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();

    format!(
        "history.{nanos}.{}.{}.{}",
        safe_history_id_component(project_id),
        safe_history_id_component(action),
        safe_history_id_component(suffix)
    )
}

fn safe_history_id_component(value: &str) -> String {
    let safe = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches(|character| matches!(character, '.' | '-'))
        .to_string();

    if safe.is_empty() {
        "entry".to_string()
    } else {
        safe
    }
}

fn history_content_kind_for_path(path: &str) -> ProjectHistoryFileContentKind {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".json") {
        ProjectHistoryFileContentKind::Json
    } else if lower.ends_with(".txt") || lower.ends_with(".md") {
        ProjectHistoryFileContentKind::Text
    } else if lower.ends_with(".png") {
        ProjectHistoryFileContentKind::Png
    } else {
        ProjectHistoryFileContentKind::Binary
    }
}

fn project_content_hash_for_file_hashes<'a>(
    hashes: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> String {
    let mut entries = hashes
        .into_iter()
        .map(|(path, hash)| format!("{path}={hash}"))
        .collect::<Vec<_>>();
    entries.sort();

    content_hash_for_bytes(entries.join("\n").as_bytes())
}

fn history_delta_bytes(
    action: &str,
    changed_files: &[ProjectHistoryChangedFile],
) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(&serde_json::json!({
        "schemaVersion": 0,
        "action": action,
        "changedFiles": changed_files,
    }))
    .map_err(|error| format!("Failed to encode project history delta: {error}"))
}

fn sprite_import_project_root(request: &SpriteAssetImportRequest) -> PathBuf {
    sprite_import_project_root_from_value(&request.project_root)
}

fn sprite_import_project_root_from_value(project_root: &str) -> PathBuf {
    if project_root.trim().is_empty() {
        workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")))
    } else {
        PathBuf::from(project_root.trim())
    }
}

fn sprite_import_source_file_path(project_root: &Path, source_path: &str) -> PathBuf {
    let source_path = PathBuf::from(source_path.trim());

    if source_path.is_absolute() {
        source_path
    } else {
        project_root.join(source_path)
    }
}

fn sprite_import_target_path(request: &SpriteAssetImportRequest) -> Result<String, String> {
    let target_path = request
        .target_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| {
            format!(
                "{ASSETS_DIR}/sprites/{}.png",
                sanitize_asset_id_for_filename(&request.asset_id)
            )
        });

    if target_path.trim().is_empty() {
        return Err("Target sprite asset path must not be empty.".to_string());
    }

    Ok(target_path.replace('\\', "/"))
}

fn sprite_import_preview_registry_path(
    request: &SpriteAssetImportRequest,
) -> Result<String, String> {
    if request
        .target_path
        .as_deref()
        .is_some_and(|path| !path.trim().is_empty())
        || Path::new(&request.source_path).is_absolute()
    {
        let target_path = sprite_import_target_path(request)?;
        validate_sprite_import_target_path(&target_path)?;
        Ok(target_path)
    } else {
        Ok(request.source_path.trim().replace('\\', "/"))
    }
}

fn validate_sprite_import_target_path(target_path: &str) -> Result<(), String> {
    let path = Path::new(target_path);

    if path.is_absolute() {
        return Err(format!(
            "Target sprite asset path `{target_path}` must be relative to the project folder."
        ));
    }

    if path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(format!(
            "Target sprite asset path `{target_path}` must not contain parent directory components."
        ));
    }

    if path
        .components()
        .next()
        .and_then(|component| match component {
            std::path::Component::Normal(value) => value.to_str(),
            _ => None,
        })
        != Some(ASSETS_DIR)
    {
        return Err(format!(
            "Target sprite asset path `{target_path}` must be inside the `{ASSETS_DIR}` folder."
        ));
    }

    if !target_path.to_ascii_lowercase().ends_with(".png") {
        return Err(format!(
            "Target sprite asset path `{target_path}` must use the .png extension."
        ));
    }

    Ok(())
}

fn sprite_import_registry_entry(
    asset_id: &str,
    name: &str,
    source_path: &str,
    metadata: &SpriteImageMetadata,
    content_hash: Option<String>,
) -> AssetRegistryEntry {
    let mut entry = AssetRegistryEntry::new(
        asset_id,
        name,
        AssetKind::Sprite,
        source_path,
        vec!["sprite".to_string(), "imported".to_string()],
    );
    entry.content_hash = content_hash.clone();
    entry.files = vec![AssetFileRef {
        path: source_path.to_string(),
        role: AssetFileRole::Source,
        content_hash,
    }];
    entry.provenance = Some(AssetProvenance {
        author: None,
        source_url: None,
        created_with_tiles_version: Some(env!("CARGO_PKG_VERSION").to_string()),
        derived_from_asset_id: None,
        derived_from_version: None,
        generated_by: None,
        generator_version: None,
        seed: None,
        generator_recipe_id: None,
        generator_recipe_path: None,
        generator_parameters_hash: None,
    });
    entry.license = Some(AssetLicenseMetadata {
        id: None,
        name: None,
        commercial_use_allowed: None,
        redistribution_allowed: None,
    });
    entry.license_status = AssetLicenseStatus::Incomplete;
    entry.sprite_source = Some(SpriteRegistrySource {
        source_type: SpriteRegistrySourceType::SingleImage,
        path: source_path.to_string(),
        width: Some(metadata.size.width),
        height: Some(metadata.size.height),
        grid: None,
        frames: vec![SpriteRegistryFrame {
            id: "default".to_string(),
            rect: PixelRect {
                x: 0,
                y: 0,
                width: metadata.size.width,
                height: metadata.size.height,
            },
            pivot: None,
            tags: vec!["default".to_string()],
        }],
    });
    entry
}

fn apply_sprite_import_metadata_defaults(
    entry: &mut AssetRegistryEntry,
    defaults: Option<&SpriteAssetImportMetadataDefaults>,
) {
    let Some(defaults) = defaults else {
        return;
    };

    if let Some(provenance) = &defaults.provenance {
        entry.provenance = Some(provenance.clone());
    }

    if let Some(license) = &defaults.license {
        entry.license = Some(license.clone());
    }

    if let Some(license_status) = &defaults.license_status {
        entry.license_status = license_status.clone();
    }
}

fn sprite_batch_item_import_request(
    project_root: &str,
    item: &BatchSpriteAssetImportItem,
    reserved_asset_ids: &mut HashSet<String>,
) -> SpriteAssetImportRequest {
    let asset_id = sprite_batch_item_asset_id(item, reserved_asset_ids);
    SpriteAssetImportRequest {
        project_root: project_root.trim().to_string(),
        name: sprite_batch_item_name(item, &asset_id),
        asset_id,
        source_path: item.source_path.trim().to_string(),
        target_path: item
            .target_path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(ToOwned::to_owned),
    }
}

fn sprite_batch_item_asset_id(
    item: &BatchSpriteAssetImportItem,
    reserved_asset_ids: &mut HashSet<String>,
) -> String {
    if let Some(asset_id) = item
        .asset_id
        .as_deref()
        .map(str::trim)
        .filter(|asset_id| !asset_id.is_empty())
    {
        return asset_id.to_string();
    }

    let base_asset_id = sprite_batch_item_base_asset_id(&item.source_path);
    let mut asset_id = base_asset_id.clone();
    let mut suffix = 2;

    while reserved_asset_ids.contains(&asset_id) {
        asset_id = format!("{base_asset_id}.{suffix}");
        suffix += 1;
    }

    reserved_asset_ids.insert(asset_id.clone());
    asset_id
}

fn sprite_batch_item_base_asset_id(source_path: &str) -> String {
    let file_stem = Path::new(source_path.trim())
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("sprite");
    let sanitized = sanitize_asset_id_for_filename(file_stem);

    format!("sprite.{sanitized}")
}

fn sprite_batch_item_name(item: &BatchSpriteAssetImportItem, asset_id: &str) -> String {
    if let Some(name) = item
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        return name.to_string();
    }

    Path::new(item.source_path.trim())
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| stem.replace(['_', '-', '.'], " "))
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| asset_id.to_string())
}

fn sprite_import_result_warnings(result: &SpriteAssetImportResult) -> Vec<String> {
    let Some(entry) = &result.registry_entry else {
        return Vec::new();
    };
    let mut warnings = Vec::new();

    if !matches!(entry.license_status, AssetLicenseStatus::Complete) {
        warnings.push(
            "License metadata is incomplete; confirm usage rights before sharing this asset."
                .to_string(),
        );
    }

    if entry
        .provenance
        .as_ref()
        .is_some_and(|provenance| provenance.author.is_none() && provenance.source_url.is_none())
    {
        warnings.push(
            "Provenance author/source URL is incomplete; record where this sprite came from."
                .to_string(),
        );
    }

    warnings
}

fn sanitize_asset_id_for_filename(asset_id: &str) -> String {
    let sanitized: String = asset_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
                character
            } else {
                '_'
            }
        })
        .collect();

    let sanitized = sanitized.trim_matches('.');
    if sanitized.is_empty() {
        "sprite".to_string()
    } else {
        sanitized.to_string()
    }
}

fn content_hash_for_bytes(bytes: &[u8]) -> String {
    const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;

    let mut hash = FNV_OFFSET_BASIS;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }

    format!("fnv1a64:{hash:016x}")
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveSlotMetadata {
    slot_id: String,
    path: String,
    exists: bool,
    snapshot_id: Option<String>,
    project_id: Option<String>,
    scene_id: Option<String>,
    active_map_id: Option<String>,
    player_entity_id: Option<String>,
    created_at_utc: Option<String>,
    elapsed_seconds: Option<f32>,
    invalid_reason: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveSlotList {
    storage_path: String,
    storage_profile: String,
    slots: Vec<SaveSlotMetadata>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveSlotOperation {
    ok: bool,
    message: String,
    slot: SaveSlotMetadata,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveSlotResetOperation {
    ok: bool,
    message: String,
    deleted_count: usize,
    slot_list: SaveSlotList,
}

#[derive(Debug)]
enum SaveSlotError {
    InvalidSlotId { slot_id: String },
    StorageIo { path: PathBuf, reason: String },
    SnapshotJson { path: PathBuf, reason: String },
    SnapshotInvalid { path: PathBuf, reason: String },
}

impl fmt::Display for SaveSlotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSlotId { slot_id } => write!(
                formatter,
                "Save slot `{slot_id}` is invalid. Use letters, numbers, hyphen, or underscore."
            ),
            Self::StorageIo { path, reason } => {
                write!(
                    formatter,
                    "Save storage failed at {}: {reason}",
                    path.display()
                )
            }
            Self::SnapshotJson { path, reason } => write!(
                formatter,
                "Save snapshot JSON could not be read at {}: {reason}",
                path.display()
            ),
            Self::SnapshotInvalid { path, reason } => write!(
                formatter,
                "Save snapshot is invalid at {}: {reason}",
                path.display()
            ),
        }
    }
}

#[tauri::command]
fn list_runtime_save_slots() -> Result<SaveSlotList, String> {
    let workspace_root = workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")));

    list_runtime_save_slots_from(&runtime_save_storage_path(&workspace_root))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn save_runtime_snapshot(slot_id: String) -> Result<SaveSlotOperation, String> {
    let workspace_root = workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")));

    save_runtime_snapshot_to(&runtime_save_storage_path(&workspace_root), &slot_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn load_runtime_snapshot(slot_id: String) -> Result<SaveSlotOperation, String> {
    let workspace_root = workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")));

    load_runtime_snapshot_from(&runtime_save_storage_path(&workspace_root), &slot_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn delete_runtime_save_slot(slot_id: String) -> Result<SaveSlotOperation, String> {
    let workspace_root = workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")));

    delete_runtime_save_slot_from(&runtime_save_storage_path(&workspace_root), &slot_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn reset_runtime_save_slots() -> Result<SaveSlotResetOperation, String> {
    let workspace_root = workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")));

    reset_runtime_save_slots_from(&runtime_save_storage_path(&workspace_root))
        .map_err(|error| error.to_string())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewLaunch {
    launched: bool,
    process_id: u32,
    command: String,
    snapshot_root: String,
    snapshot_path: String,
    snapshot_schema_version: u32,
    snapshot_is_temporary: bool,
    cleaned_snapshot_count: usize,
    validation: PlaytestSnapshotValidationReport,
    domain_report: PlaytestDomainReport,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaytestDomainReport {
    scenario_count: usize,
    output_count: usize,
    diagnostic_count: usize,
    scenarios: Vec<PlaytestDomainScenario>,
    runtime_requests: PlaytestRuntimeRequests,
    layer_states: Vec<PlaytestLayerStateSummary>,
    variables: Vec<PlaytestVariableSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaytestDomainScenario {
    id: String,
    event_id: String,
    label: String,
    outputs: Vec<String>,
    diagnostics: Vec<PlaytestDomainDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaytestDomainDiagnostic {
    severity: String,
    code: String,
    message: String,
    event_id: Option<String>,
    action_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaytestRuntimeRequests {
    active_map_id: String,
    dialogue_ids: Vec<String>,
    particle_emitters: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaytestLayerStateSummary {
    map_id: String,
    layer_id: String,
    visible: bool,
    opacity: f32,
    persistence: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaytestVariableSummary {
    scope: String,
    variable_id: String,
    value: String,
}

#[derive(Debug)]
enum PreviewLaunchError {
    BinaryUnavailable { path: PathBuf },
    SnapshotWriteFailed { path: PathBuf, reason: String },
    SpawnFailed { path: PathBuf, reason: String },
    SidecarUnavailable { name: String, reason: String },
    SidecarSpawnFailed { name: String, reason: String },
}

impl fmt::Display for PreviewLaunchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BinaryUnavailable { path } => write!(
                formatter,
                "Native preview binary was not found at {}. Build it with `cargo build -p tiles-native-preview` before launching from the desktop shell.",
                path.display()
            ),
            Self::SnapshotWriteFailed { path, reason } => write!(
                formatter,
                "Failed to write native playtest snapshot at {}: {reason}",
                path.display()
            ),
            Self::SpawnFailed { path, reason } => write!(
                formatter,
                "Failed to launch native playtest at {}: {reason}",
                path.display()
            ),
            Self::SidecarUnavailable { name, reason } => write!(
                formatter,
                "Packaged native preview sidecar `{name}` could not be resolved from Tauri external binary `{}`: {reason}. Run `npm run sidecar:prepare -- --release` before packaging and verify the suffixed binary exists under `apps/desktop/src-tauri/binaries`.",
                native_preview_sidecar_external_bin()
            ),
            Self::SidecarSpawnFailed { name, reason } => write!(
                formatter,
                "Failed to launch packaged native preview sidecar `{name}`: {reason}"
            ),
        }
    }
}

#[tauri::command]
fn launch_native_preview(
    app: tauri::AppHandle,
    scene: SceneDocument,
) -> Result<PreviewLaunch, String> {
    launch_native_playtest(app, scene)
}

#[tauri::command]
fn launch_native_playtest(
    app: tauri::AppHandle,
    scene: SceneDocument,
) -> Result<PreviewLaunch, String> {
    let workspace_root = workspace_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")));

    if let Err(error) = scene.validate() {
        let validation = blocked_scene_validation_report(error.to_string());
        return Ok(blocked_preview_launch(
            None,
            validation,
            "Native playtest blocked by scene validation diagnostics.",
            failed_playtest_domain_report("sceneInvalid", error.to_string()),
        ));
    }

    launch_native_preview_from(
        Some(&app),
        &workspace_root,
        &scene,
        native_preview_launch_strategy(),
    )
    .map_err(|error| error.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NativePreviewLaunchStrategy {
    DevelopmentBinary,
    PackagedSidecar,
}

fn native_preview_launch_strategy() -> NativePreviewLaunchStrategy {
    if cfg!(debug_assertions) {
        NativePreviewLaunchStrategy::DevelopmentBinary
    } else {
        NativePreviewLaunchStrategy::PackagedSidecar
    }
}

fn launch_native_preview_from(
    app: Option<&tauri::AppHandle>,
    workspace_root: &Path,
    scene_document: &SceneDocument,
    strategy: NativePreviewLaunchStrategy,
) -> Result<PreviewLaunch, PreviewLaunchError> {
    match strategy {
        NativePreviewLaunchStrategy::DevelopmentBinary => {
            launch_native_preview_from_debug_binary(workspace_root, scene_document)
        }
        NativePreviewLaunchStrategy::PackagedSidecar => {
            let app = app.ok_or_else(|| PreviewLaunchError::SidecarUnavailable {
                name: native_preview_sidecar_name().to_string(),
                reason: "A Tauri AppHandle is required for packaged sidecar launch.".to_string(),
            })?;

            launch_native_preview_from_sidecar(app, workspace_root, scene_document)
        }
    }
}

fn launch_native_preview_from_debug_binary(
    workspace_root: &Path,
    scene_document: &SceneDocument,
) -> Result<PreviewLaunch, PreviewLaunchError> {
    let binary_path = native_preview_binary_path(workspace_root);

    if !binary_path.is_file() {
        return Err(PreviewLaunchError::BinaryUnavailable { path: binary_path });
    }

    let snapshot = preview_snapshot_for_launch(scene_document);
    let validation = validate_playtest_snapshot_for_launch(&snapshot);
    let domain_report = evaluate_playtest_domain_flow(scene_document);
    if !validation.launch_allowed {
        return Ok(blocked_preview_launch(
            Some(&snapshot),
            validation,
            "Native playtest blocked by snapshot validation diagnostics.",
            domain_report,
        ));
    }

    let snapshot_files = write_playtest_snapshot(&snapshot)?;
    let child = ProcessCommand::new(&binary_path)
        .current_dir(workspace_root)
        .arg("--snapshot")
        .arg(&snapshot_files.snapshot_path)
        .spawn()
        .map_err(|error| PreviewLaunchError::SpawnFailed {
            path: binary_path.clone(),
            reason: error.to_string(),
        })?;
    let cleaned_snapshot_count =
        mark_and_cleanup_successful_playtest_snapshot(&snapshot_files.snapshot_root);
    let command = format!(
        "{} --snapshot {}",
        binary_path.display(),
        snapshot_files.snapshot_path.display()
    );

    Ok(PreviewLaunch {
        launched: true,
        process_id: child.id(),
        command,
        snapshot_root: snapshot_files.snapshot_root.display().to_string(),
        snapshot_path: snapshot_files.snapshot_path.display().to_string(),
        snapshot_schema_version: snapshot.schema_version,
        snapshot_is_temporary: true,
        cleaned_snapshot_count,
        validation,
        domain_report,
        message: "Native playtest launched with a temporary scene snapshot.".to_string(),
    })
}

fn launch_native_preview_from_sidecar(
    app: &tauri::AppHandle,
    workspace_root: &Path,
    scene_document: &SceneDocument,
) -> Result<PreviewLaunch, PreviewLaunchError> {
    let snapshot = preview_snapshot_for_launch(scene_document);
    let validation = validate_playtest_snapshot_for_launch(&snapshot);
    let domain_report = evaluate_playtest_domain_flow(scene_document);
    if !validation.launch_allowed {
        return Ok(blocked_preview_launch(
            Some(&snapshot),
            validation,
            "Native playtest sidecar blocked by snapshot validation diagnostics.",
            domain_report,
        ));
    }

    let snapshot_files = write_playtest_snapshot(&snapshot)?;
    let snapshot_arg = snapshot_files.snapshot_path.display().to_string();
    let sidecar_name = native_preview_sidecar_name();
    let sidecar_command = app
        .shell()
        .sidecar(sidecar_name)
        .map_err(|error| PreviewLaunchError::SidecarUnavailable {
            name: sidecar_name.to_string(),
            reason: error.to_string(),
        })?
        .current_dir(workspace_root)
        .args(["--snapshot", snapshot_arg.as_str()]);
    let (_rx, child) =
        sidecar_command
            .spawn()
            .map_err(|error| PreviewLaunchError::SidecarSpawnFailed {
                name: sidecar_name.to_string(),
                reason: error.to_string(),
            })?;
    let cleaned_snapshot_count =
        mark_and_cleanup_successful_playtest_snapshot(&snapshot_files.snapshot_root);
    let command = format!(
        "{sidecar_name} --snapshot {}",
        snapshot_files.snapshot_path.display()
    );

    Ok(PreviewLaunch {
        launched: true,
        process_id: child.pid(),
        command,
        snapshot_root: snapshot_files.snapshot_root.display().to_string(),
        snapshot_path: snapshot_files.snapshot_path.display().to_string(),
        snapshot_schema_version: snapshot.schema_version,
        snapshot_is_temporary: true,
        cleaned_snapshot_count,
        validation,
        domain_report,
        message: "Packaged native playtest sidecar launched with a temporary scene snapshot."
            .to_string(),
    })
}

fn evaluate_playtest_domain_flow(scene_document: &SceneDocument) -> PlaytestDomainReport {
    let mut runtime = match RuntimePreview::new(
        scene_document.clone(),
        vec![
            tiles_core::sample_village_map(),
            tiles_core::sample_house_interior_map(),
        ],
    ) {
        Ok(runtime) => runtime,
        Err(error) => return failed_playtest_domain_report("runtimePreview", error.to_string()),
    };
    let mut evaluator = match RuntimeDomainActionEvaluator::sample() {
        Ok(evaluator) => evaluator,
        Err(error) => return failed_playtest_domain_report("domainEvaluator", error.to_string()),
    };

    let mut scenarios = Vec::new();

    runtime.set_player_position(tiles_core::ScenePosition {
        x: 8.0,
        y: 6.0,
        z: 1.0,
    });
    match runtime.activate_interaction() {
        Some(interaction) => {
            let evaluation = evaluator.evaluate_interaction(&mut runtime, &interaction);
            scenarios.push(playtest_domain_scenario(
                "guide-dialogue",
                "Guide dialogue interaction",
                &evaluation,
            ));
        }
        None => scenarios.push(failed_playtest_domain_scenario(
            "guide-dialogue",
            "Guide dialogue interaction",
            "event.guide.dialogue",
            "Guide interaction did not activate near the player.",
        )),
    }

    let door_evaluation = evaluator.evaluate_event_id(&mut runtime, "event.door.interact");
    scenarios.push(playtest_domain_scenario(
        "house-door",
        "House door map switch",
        &door_evaluation,
    ));

    let roof_evaluation = evaluator.evaluate_enter_area(&mut runtime, "area.house-roof");
    scenarios.push(playtest_domain_scenario(
        "roof-layer",
        "Roof layer trigger area",
        &roof_evaluation,
    ));

    let herb_evaluation = evaluator.evaluate_enter_area(&mut runtime, "area.herb.01");
    scenarios.push(playtest_domain_scenario(
        "herb-particle",
        "Herb particle trigger area",
        &herb_evaluation,
    ));

    let output_count = scenarios
        .iter()
        .map(|scenario| scenario.outputs.len())
        .sum::<usize>();
    let diagnostic_count = scenarios
        .iter()
        .map(|scenario| scenario.diagnostics.len())
        .sum::<usize>();
    let state = runtime.state();

    PlaytestDomainReport {
        scenario_count: scenarios.len(),
        output_count,
        diagnostic_count,
        scenarios,
        runtime_requests: PlaytestRuntimeRequests {
            active_map_id: state.active_map_id.clone(),
            dialogue_ids: state
                .dialogue_requests
                .iter()
                .map(|request| request.dialogue_id.clone())
                .collect(),
            particle_emitters: state
                .particle_requests
                .iter()
                .map(|request| request.emitter_id.clone())
                .collect(),
        },
        layer_states: state
            .layer_states
            .iter()
            .filter(|state| {
                state.persistence != tiles_runtime::RuntimeLayerPersistenceMode::Session
            })
            .map(|state| PlaytestLayerStateSummary {
                map_id: state.map_id.clone(),
                layer_id: state.layer_id.clone(),
                visible: state.visible,
                opacity: state.opacity,
                persistence: format!("{:?}", state.persistence),
            })
            .collect(),
        variables: evaluator
            .variables()
            .into_iter()
            .map(|variable| PlaytestVariableSummary {
                scope: variable.scope.as_key(),
                variable_id: variable.variable_id,
                value: variable_value_label(&variable.value),
            })
            .collect(),
    }
}

fn failed_playtest_domain_report(id: &str, message: String) -> PlaytestDomainReport {
    PlaytestDomainReport {
        scenario_count: 1,
        output_count: 0,
        diagnostic_count: 1,
        scenarios: vec![failed_playtest_domain_scenario(
            id,
            "Runtime domain setup",
            id,
            &message,
        )],
        runtime_requests: PlaytestRuntimeRequests {
            active_map_id: String::new(),
            dialogue_ids: Vec::new(),
            particle_emitters: Vec::new(),
        },
        layer_states: Vec::new(),
        variables: Vec::new(),
    }
}

fn playtest_domain_scenario(
    id: &str,
    label: &str,
    evaluation: &tiles_runtime::RuntimeDomainEvaluation,
) -> PlaytestDomainScenario {
    PlaytestDomainScenario {
        id: id.to_string(),
        event_id: evaluation.event_id.clone(),
        label: label.to_string(),
        outputs: evaluation
            .outputs
            .iter()
            .map(playtest_domain_output_label)
            .collect(),
        diagnostics: evaluation
            .diagnostics
            .iter()
            .map(|diagnostic| PlaytestDomainDiagnostic {
                severity: domain_diagnostic_severity_label(diagnostic.severity).to_string(),
                code: diagnostic.code.clone(),
                message: diagnostic.message.clone(),
                event_id: diagnostic.event_id.clone(),
                action_id: diagnostic.action_id.clone(),
            })
            .collect(),
    }
}

fn failed_playtest_domain_scenario(
    id: &str,
    label: &str,
    event_id: &str,
    message: &str,
) -> PlaytestDomainScenario {
    PlaytestDomainScenario {
        id: id.to_string(),
        event_id: event_id.to_string(),
        label: label.to_string(),
        outputs: Vec::new(),
        diagnostics: vec![PlaytestDomainDiagnostic {
            severity: "error".to_string(),
            code: "domainEvaluationFailed".to_string(),
            message: message.to_string(),
            event_id: Some(event_id.to_string()),
            action_id: None,
        }],
    }
}

fn playtest_domain_output_label(output: &RuntimeDomainActionOutput) -> String {
    match output {
        RuntimeDomainActionOutput::ShowDialogue {
            action_id,
            dialogue_id,
        } => format!("dialogue {action_id} -> {dialogue_id}"),
        RuntimeDomainActionOutput::SwitchMap(switch) => format!(
            "switchMap {}: {} -> {} via {} ({})",
            switch.action_id,
            switch.from_map_id,
            switch.to_map_id,
            switch.spawn_id.as_deref().unwrap_or("no spawn"),
            if switch.spawn_applied {
                "spawn applied"
            } else {
                "spawn skipped"
            }
        ),
        RuntimeDomainActionOutput::SetVariable {
            action_id,
            variable,
            ..
        } => format!(
            "variable {action_id}: {}/{} = {}",
            variable.scope.as_key(),
            variable.variable_id,
            variable_value_label(&variable.value)
        ),
        RuntimeDomainActionOutput::SetLayer { action_id, result } => format!(
            "layer {action_id}: {}/{} visible={} opacity={:.2} persistence={:?}",
            result.state.map_id,
            result.state.layer_id,
            result.state.visible,
            result.state.opacity,
            result.state.persistence
        ),
        RuntimeDomainActionOutput::SpawnParticle {
            action_id,
            emitter_id,
            target_id,
        } => format!(
            "particle {action_id}: {emitter_id} -> {}",
            target_id.as_deref().unwrap_or("no target")
        ),
        RuntimeDomainActionOutput::GiveItemPlaceholder {
            action_id,
            item_id,
            quantity,
        } => format!("giveItem {action_id}: {item_id} x{quantity}"),
        RuntimeDomainActionOutput::Unsupported {
            action_id,
            action_kind,
        } => format!("unsupported {action_id}: {action_kind}"),
    }
}

fn domain_diagnostic_severity_label(severity: RuntimeDomainDiagnosticSeverity) -> &'static str {
    match severity {
        RuntimeDomainDiagnosticSeverity::Warning => "warning",
        RuntimeDomainDiagnosticSeverity::Error => "error",
    }
}

fn variable_value_label(value: &VariableValue) -> String {
    match value {
        VariableValue::Boolean { value } => value.to_string(),
        VariableValue::Number { value } => value.to_string(),
        VariableValue::Text { value } => value.clone(),
    }
}

fn validate_playtest_snapshot_for_launch(
    snapshot: &PreviewSnapshot,
) -> PlaytestSnapshotValidationReport {
    let profile = standard_runtime_safety_budget_profile();
    validate_playtest_snapshot(snapshot, &profile)
}

fn blocked_scene_validation_report(reason: String) -> PlaytestSnapshotValidationReport {
    let profile = standard_runtime_safety_budget_profile();
    let usage = RuntimeSafetyBudgetUsage::default();
    let budget_check = profile.check_usage(&usage);
    let diagnostics = vec![PlaytestSnapshotDiagnostic::error(
        "sceneInvalid",
        format!("Scene document is invalid: {reason}"),
    )];

    PlaytestSnapshotValidationReport {
        launch_allowed: false,
        safety_budget_profile_id: profile.id,
        error_count: diagnostics.len(),
        warning_count: 0,
        usage,
        budget_check,
        diagnostics,
    }
}

fn blocked_preview_launch(
    snapshot: Option<&PreviewSnapshot>,
    validation: PlaytestSnapshotValidationReport,
    message: impl Into<String>,
    domain_report: PlaytestDomainReport,
) -> PreviewLaunch {
    PreviewLaunch {
        launched: false,
        process_id: 0,
        command: String::new(),
        snapshot_root: String::new(),
        snapshot_path: String::new(),
        snapshot_schema_version: snapshot
            .map(|snapshot| snapshot.schema_version)
            .unwrap_or(0),
        snapshot_is_temporary: false,
        cleaned_snapshot_count: 0,
        validation,
        domain_report,
        message: message.into(),
    }
}

fn preview_snapshot_for_launch(scene_document: &SceneDocument) -> PreviewSnapshot {
    let mut preview_scene = default_preview_scene();
    let columns = scene_document.entities.len().clamp(4, 32) as u32;
    let rows = (scene_document.map_ids.len().max(1) * 5).clamp(4, 20) as u32;

    preview_scene.grid.columns = columns;
    preview_scene.grid.rows = rows;
    preview_scene.grid.world_width = columns as f32 * 0.1125;
    preview_scene.grid.world_height = rows as f32 * 0.145;

    let mut snapshot = preview_snapshot(&preview_scene, 0.0);
    snapshot.source = format!("tiles-engine.desktop.scene:{}", scene_document.id);
    snapshot.lighting = preview_lighting_for_launch(&preview_scene);
    snapshot
}

fn preview_lighting_for_launch(preview_scene: &tiles_renderer::PreviewScene) -> PreviewLighting {
    let world = sample_playtest_light_query_world();

    runtime_light_query_world_to_preview_lighting(&world, preview_scene)
}

fn sample_playtest_light_query_world() -> RuntimeLightQueryWorld {
    let mut world = tiles_runtime::sample_lamp_light_query_world();
    let flashlight = tiles_runtime::sample_flashlight_light_query_world();

    world.lights.extend(flashlight.lights);
    world.occluders.extend(flashlight.occluders);
    world
}

fn runtime_light_query_world_to_preview_lighting(
    world: &RuntimeLightQueryWorld,
    preview_scene: &tiles_renderer::PreviewScene,
) -> PreviewLighting {
    let transform = PreviewLightingTransform::from_world(world, preview_scene);

    PreviewLighting {
        ambient_color: [
            world.ambient.color.red,
            world.ambient.color.green,
            world.ambient.color.blue,
        ],
        ambient_intensity: world.ambient.intensity(),
        lights: world
            .lights
            .iter()
            .map(|light| preview_light_from_runtime(light, &transform))
            .collect(),
        occluders: world
            .occluders
            .iter()
            .map(|occluder| preview_occluder_from_runtime(occluder, &transform))
            .collect(),
        probes: preview_light_probes_from_runtime(world, &transform),
    }
}

fn preview_light_from_runtime(
    light: &RuntimeResolvedLight,
    transform: &PreviewLightingTransform,
) -> PreviewLight {
    PreviewLight {
        id: light.light_id.clone(),
        kind: if light.direction_degrees.is_some() && light.cone_angle_degrees.is_some() {
            PreviewLightKind::Cone
        } else {
            PreviewLightKind::Point
        },
        position: transform.position(light.position),
        direction_degrees: light.direction_degrees,
        cone_angle_degrees: light.cone_angle_degrees,
        color: [light.color.red, light.color.green, light.color.blue],
        intensity: light.intensity,
        radius: transform.length(light.radius),
        falloff: preview_falloff_from_runtime(light.falloff),
        enabled: light.enabled,
    }
}

fn preview_occluder_from_runtime(
    occluder: &tiles_runtime::RuntimeLightOccluder,
    transform: &PreviewLightingTransform,
) -> PreviewLightOccluder {
    let shape = match occluder.shape {
        RuntimeLightOccluderShape::None => PreviewLightOccluderShape::None,
        RuntimeLightOccluderShape::Rect {
            center,
            width,
            height,
        } => PreviewLightOccluderShape::Rect {
            center: transform.position(center),
            width: transform.length(width),
            height: transform.length(height),
        },
        RuntimeLightOccluderShape::Circle { center, radius } => PreviewLightOccluderShape::Circle {
            center: transform.position(center),
            radius: transform.length(radius),
        },
    };

    PreviewLightOccluder {
        id: occluder.id.clone(),
        shape,
        opacity: occluder.opacity,
    }
}

fn preview_light_probes_from_runtime(
    world: &RuntimeLightQueryWorld,
    transform: &PreviewLightingTransform,
) -> Vec<PreviewLightProbe> {
    let mut probes = Vec::new();

    for light in &world.lights {
        let result = world.light_level_at(light.position);
        probes.push(PreviewLightProbe {
            id: format!("probe.{}.origin", light.light_id),
            position: transform.position(result.position),
            ambient_level: result.ambient_level,
            direct_level: result.direct_level,
            total_level: result.total_level,
        });

        if let (Some(direction_degrees), Some(_cone_angle_degrees)) =
            (light.direction_degrees, light.cone_angle_degrees)
        {
            let direction = direction_degrees.to_radians();
            let beam_position = tiles_core::ScenePosition {
                x: light.position.x + direction.cos() * light.radius * 0.45,
                y: light.position.y + direction.sin() * light.radius * 0.45,
                z: light.position.z,
            };
            let result = world.light_level_at(beam_position);
            probes.push(PreviewLightProbe {
                id: format!("probe.{}.beam", light.light_id),
                position: transform.position(result.position),
                ambient_level: result.ambient_level,
                direct_level: result.direct_level,
                total_level: result.total_level,
            });
        }
    }

    probes
}

fn preview_falloff_from_runtime(falloff: tiles_core::LightFalloff) -> PreviewLightFalloff {
    match falloff {
        tiles_core::LightFalloff::Linear => PreviewLightFalloff::Linear,
        tiles_core::LightFalloff::Smooth => PreviewLightFalloff::Smooth,
        tiles_core::LightFalloff::InverseSquared => PreviewLightFalloff::InverseSquared,
    }
}

#[derive(Debug, Clone, Copy)]
struct PreviewLightingTransform {
    center: [f32; 2],
    scale: f32,
}

impl PreviewLightingTransform {
    fn from_world(
        world: &RuntimeLightQueryWorld,
        preview_scene: &tiles_renderer::PreviewScene,
    ) -> Self {
        let bounds = RuntimeLightingBounds::from_world(world);
        let source_width = (bounds.max_x - bounds.min_x).max(1.0);
        let source_height = (bounds.max_y - bounds.min_y).max(1.0);
        let scale_x = preview_scene.grid.world_width * 0.8 / source_width;
        let scale_y = preview_scene.grid.world_height * 0.8 / source_height;

        Self {
            center: [
                (bounds.min_x + bounds.max_x) * 0.5,
                (bounds.min_y + bounds.max_y) * 0.5,
            ],
            scale: scale_x.min(scale_y).max(0.01),
        }
    }

    fn position(&self, position: tiles_core::ScenePosition) -> [f32; 3] {
        [
            (position.x - self.center[0]) * self.scale,
            (position.y - self.center[1]) * self.scale,
            position.z * self.scale,
        ]
    }

    fn length(&self, length: f32) -> f32 {
        (length * self.scale).max(0.01)
    }
}

#[derive(Debug, Clone, Copy)]
struct RuntimeLightingBounds {
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
}

impl RuntimeLightingBounds {
    fn from_world(world: &RuntimeLightQueryWorld) -> Self {
        let mut bounds = Self {
            min_x: -1.0,
            max_x: 1.0,
            min_y: -1.0,
            max_y: 1.0,
        };

        for light in &world.lights {
            bounds.include_position(light.position);
        }

        for occluder in &world.occluders {
            match occluder.shape {
                RuntimeLightOccluderShape::None => {}
                RuntimeLightOccluderShape::Rect {
                    center,
                    width,
                    height,
                } => bounds.include_extents(center, width * 0.5, height * 0.5),
                RuntimeLightOccluderShape::Circle { center, radius } => {
                    bounds.include_extents(center, radius, radius);
                }
            }
        }

        bounds
    }

    fn include_position(&mut self, position: tiles_core::ScenePosition) {
        self.min_x = self.min_x.min(position.x);
        self.max_x = self.max_x.max(position.x);
        self.min_y = self.min_y.min(position.y);
        self.max_y = self.max_y.max(position.y);
    }

    fn include_extents(&mut self, center: tiles_core::ScenePosition, half_x: f32, half_y: f32) {
        self.min_x = self.min_x.min(center.x - half_x);
        self.max_x = self.max_x.max(center.x + half_x);
        self.min_y = self.min_y.min(center.y - half_y);
        self.max_y = self.max_y.max(center.y + half_y);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PlaytestSnapshotFiles {
    snapshot_root: PathBuf,
    snapshot_path: PathBuf,
}

fn write_playtest_snapshot(
    snapshot: &PreviewSnapshot,
) -> Result<PlaytestSnapshotFiles, PreviewLaunchError> {
    let snapshot_root = playtest_snapshot_run_root();
    write_playtest_snapshot_to(&snapshot_root, snapshot)
}

fn write_playtest_snapshot_to(
    snapshot_root: &Path,
    snapshot: &PreviewSnapshot,
) -> Result<PlaytestSnapshotFiles, PreviewLaunchError> {
    let snapshot_path = playtest_snapshot_path(snapshot_root);

    snapshot
        .validate()
        .map_err(|error| PreviewLaunchError::SnapshotWriteFailed {
            path: snapshot_path.clone(),
            reason: error.to_string(),
        })?;

    if let Some(parent) = snapshot_path.parent() {
        fs::create_dir_all(parent).map_err(|error| PreviewLaunchError::SnapshotWriteFailed {
            path: snapshot_path.clone(),
            reason: error.to_string(),
        })?;
    }

    let json = serde_json::to_vec_pretty(snapshot).map_err(|error| {
        PreviewLaunchError::SnapshotWriteFailed {
            path: snapshot_path.clone(),
            reason: error.to_string(),
        }
    })?;

    fs::write(&snapshot_path, json).map_err(|error| PreviewLaunchError::SnapshotWriteFailed {
        path: snapshot_path.clone(),
        reason: error.to_string(),
    })?;

    Ok(PlaytestSnapshotFiles {
        snapshot_root: snapshot_root.to_path_buf(),
        snapshot_path,
    })
}

fn workspace_root_from_manifest(manifest_dir: &Path) -> PathBuf {
    manifest_dir
        .ancestors()
        .nth(3)
        .unwrap_or(manifest_dir)
        .to_path_buf()
}

fn native_preview_binary_path(workspace_root: &Path) -> PathBuf {
    workspace_root
        .join("target")
        .join("debug")
        .join(native_preview_binary_name())
}

fn playtest_snapshot_cache_root() -> PathBuf {
    std::env::temp_dir()
        .join("tiles-engine")
        .join("playtest-snapshots")
}

fn playtest_snapshot_run_root() -> PathBuf {
    let unix_nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);

    playtest_snapshot_cache_root().join(format!("playtest-{unix_nanos}-{}", std::process::id()))
}

fn playtest_snapshot_path(snapshot_root: &Path) -> PathBuf {
    snapshot_root.join(PLAYTEST_SNAPSHOT_FILE_NAME)
}

fn playtest_launch_marker_path(snapshot_root: &Path) -> PathBuf {
    snapshot_root.join(PLAYTEST_LAUNCH_MARKER_FILE_NAME)
}

fn mark_and_cleanup_successful_playtest_snapshot(snapshot_root: &Path) -> usize {
    let marker_path = playtest_launch_marker_path(snapshot_root);
    let marker = format!("launchedAt={}\n", current_dev_timestamp());

    if fs::write(&marker_path, marker).is_err() {
        return 0;
    }

    cleanup_successful_playtest_snapshots(&playtest_snapshot_cache_root(), snapshot_root)
        .unwrap_or(0)
}

fn cleanup_successful_playtest_snapshots(
    cache_root: &Path,
    current_snapshot_root: &Path,
) -> Result<usize, io::Error> {
    if !cache_root.is_dir() {
        return Ok(0);
    }

    let mut successful_roots = fs::read_dir(cache_root)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter(|path| playtest_launch_marker_path(path).is_file())
        .collect::<Vec<_>>();

    successful_roots.sort_by(|left, right| {
        right
            .file_name()
            .unwrap_or_default()
            .cmp(left.file_name().unwrap_or_default())
    });

    let mut retained_successes = 0usize;
    let mut removed_count = 0usize;

    for root in successful_roots {
        if root == current_snapshot_root {
            retained_successes += 1;
            continue;
        }

        if retained_successes < PLAYTEST_SUCCESSFUL_SNAPSHOT_RETAIN_COUNT {
            retained_successes += 1;
            continue;
        }

        fs::remove_dir_all(root)?;
        removed_count += 1;
    }

    Ok(removed_count)
}

fn runtime_save_storage_path(_workspace_root: &Path) -> PathBuf {
    runtime_save_storage_path_for_project(PLAYTEST_SAVE_PROJECT_ID)
}

fn runtime_save_storage_path_for_project(project_id: &str) -> PathBuf {
    RuntimeSaveStorageAdapter::playtest(project_id)
        .map(|adapter| adapter.root().to_path_buf())
        .unwrap_or_else(|_| {
            tiles_core::playtest_save_directory_for_platform(
                RuntimeSavePlatform::current(),
                std::env::temp_dir(),
                project_id,
            )
            .unwrap_or_else(|_| {
                std::env::temp_dir()
                    .join("tiles-engine")
                    .join("playtest-saves")
                    .join(project_id)
            })
        })
}

fn default_save_slot_ids() -> [&'static str; 3] {
    ["slot-1", "slot-2", "slot-3"]
}

fn list_runtime_save_slots_from(storage_path: &Path) -> Result<SaveSlotList, SaveSlotError> {
    let mut slot_ids = BTreeSet::new();
    for slot_id in default_save_slot_ids() {
        slot_ids.insert(slot_id.to_string());
    }
    for slot_id in tiles_core::list_runtime_save_slot_ids(storage_path).map_err(|error| {
        SaveSlotError::StorageIo {
            path: storage_path.to_path_buf(),
            reason: error.to_string(),
        }
    })? {
        slot_ids.insert(slot_id);
    }

    let mut slots = Vec::new();

    for slot_id in slot_ids {
        slots.push(save_slot_metadata(storage_path, &slot_id)?);
    }

    Ok(SaveSlotList {
        storage_path: storage_path.display().to_string(),
        storage_profile: "playtest".to_string(),
        slots,
    })
}

fn save_runtime_snapshot_to(
    storage_path: &Path,
    slot_id: &str,
) -> Result<SaveSlotOperation, SaveSlotError> {
    let path = save_slot_path(storage_path, slot_id)?;

    fs::create_dir_all(storage_path).map_err(|error| SaveSlotError::StorageIo {
        path: storage_path.to_path_buf(),
        reason: error.to_string(),
    })?;

    let mut snapshot = sample_runtime_save_snapshot();
    snapshot.id = format!("save.dev.{slot_id}");
    snapshot.created_at_utc = current_dev_timestamp();

    snapshot
        .validate()
        .map_err(|error| SaveSlotError::SnapshotInvalid {
            path: path.clone(),
            reason: error.to_string(),
        })?;

    let json =
        serde_json::to_vec_pretty(&snapshot).map_err(|error| SaveSlotError::SnapshotJson {
            path: path.clone(),
            reason: error.to_string(),
        })?;

    fs::write(&path, json).map_err(|error| SaveSlotError::StorageIo {
        path: path.clone(),
        reason: error.to_string(),
    })?;

    let slot = save_slot_metadata(storage_path, slot_id)?;

    Ok(SaveSlotOperation {
        ok: true,
        message: format!(
            "Saved runtime snapshot `{}` to `{}`.",
            snapshot.id,
            path.display()
        ),
        slot,
    })
}

fn load_runtime_snapshot_from(
    storage_path: &Path,
    slot_id: &str,
) -> Result<SaveSlotOperation, SaveSlotError> {
    let snapshot = read_runtime_snapshot(storage_path, slot_id)?;
    let slot = save_slot_metadata(storage_path, slot_id)?;

    Ok(SaveSlotOperation {
        ok: true,
        message: format!(
            "Loaded runtime snapshot `{}` for map `{}`.",
            snapshot.id, snapshot.active_map_id
        ),
        slot,
    })
}

fn delete_runtime_save_slot_from(
    storage_path: &Path,
    slot_id: &str,
) -> Result<SaveSlotOperation, SaveSlotError> {
    let path = save_slot_path(storage_path, slot_id)?;
    let existed = path.is_file();

    if existed {
        fs::remove_file(&path).map_err(|error| SaveSlotError::StorageIo {
            path: path.clone(),
            reason: error.to_string(),
        })?;
    }

    let slot = save_slot_metadata(storage_path, slot_id)?;
    let message = if existed {
        format!(
            "Deleted playtest save `{slot_id}` from `{}`.",
            path.display()
        )
    } else {
        format!("Playtest save `{slot_id}` was already empty.")
    };

    Ok(SaveSlotOperation {
        ok: true,
        message,
        slot,
    })
}

fn reset_runtime_save_slots_from(
    storage_path: &Path,
) -> Result<SaveSlotResetOperation, SaveSlotError> {
    let slot_ids = tiles_core::list_runtime_save_slot_ids(storage_path).map_err(|error| {
        SaveSlotError::StorageIo {
            path: storage_path.to_path_buf(),
            reason: error.to_string(),
        }
    })?;
    let mut deleted_count = 0usize;

    for slot_id in slot_ids {
        let path = save_slot_path(storage_path, &slot_id)?;
        if path.is_file() {
            fs::remove_file(&path).map_err(|error| SaveSlotError::StorageIo {
                path: path.clone(),
                reason: error.to_string(),
            })?;
            deleted_count += 1;
        }
    }

    let slot_list = list_runtime_save_slots_from(storage_path)?;

    Ok(SaveSlotResetOperation {
        ok: true,
        message: format!("Reset {deleted_count} playtest save(s) for this project."),
        deleted_count,
        slot_list,
    })
}

fn read_runtime_snapshot(
    storage_path: &Path,
    slot_id: &str,
) -> Result<RuntimeSaveSnapshot, SaveSlotError> {
    let path = save_slot_path(storage_path, slot_id)?;
    let json = fs::read_to_string(&path).map_err(|error| SaveSlotError::StorageIo {
        path: path.clone(),
        reason: error.to_string(),
    })?;
    let snapshot: RuntimeSaveSnapshot =
        serde_json::from_str(&json).map_err(|error| SaveSlotError::SnapshotJson {
            path: path.clone(),
            reason: error.to_string(),
        })?;

    snapshot
        .validate()
        .map_err(|error| SaveSlotError::SnapshotInvalid {
            path: path.clone(),
            reason: error.to_string(),
        })?;

    Ok(snapshot)
}

fn save_slot_metadata(
    storage_path: &Path,
    slot_id: &str,
) -> Result<SaveSlotMetadata, SaveSlotError> {
    let path = save_slot_path(storage_path, slot_id)?;

    if !path.is_file() {
        return Ok(empty_save_slot_metadata(slot_id, &path));
    }

    match read_runtime_snapshot(storage_path, slot_id) {
        Ok(snapshot) => Ok(SaveSlotMetadata {
            slot_id: slot_id.to_string(),
            path: path.display().to_string(),
            exists: true,
            snapshot_id: Some(snapshot.id),
            project_id: Some(snapshot.project_id),
            scene_id: Some(snapshot.scene_id),
            active_map_id: Some(snapshot.active_map_id),
            player_entity_id: Some(snapshot.player.entity_id),
            created_at_utc: Some(snapshot.created_at_utc),
            elapsed_seconds: Some(snapshot.elapsed_seconds),
            invalid_reason: None,
        }),
        Err(error) => Ok(SaveSlotMetadata {
            slot_id: slot_id.to_string(),
            path: path.display().to_string(),
            exists: true,
            snapshot_id: None,
            project_id: None,
            scene_id: None,
            active_map_id: None,
            player_entity_id: None,
            created_at_utc: None,
            elapsed_seconds: None,
            invalid_reason: Some(error.to_string()),
        }),
    }
}

fn empty_save_slot_metadata(slot_id: &str, path: &Path) -> SaveSlotMetadata {
    SaveSlotMetadata {
        slot_id: slot_id.to_string(),
        path: path.display().to_string(),
        exists: false,
        snapshot_id: None,
        project_id: None,
        scene_id: None,
        active_map_id: None,
        player_entity_id: None,
        created_at_utc: None,
        elapsed_seconds: None,
        invalid_reason: None,
    }
}

fn save_slot_path(storage_path: &Path, slot_id: &str) -> Result<PathBuf, SaveSlotError> {
    let trimmed_slot_id = slot_id.trim();

    if trimmed_slot_id.is_empty()
        || trimmed_slot_id != slot_id
        || !trimmed_slot_id.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return Err(SaveSlotError::InvalidSlotId {
            slot_id: slot_id.to_string(),
        });
    }

    Ok(storage_path.join(format!("{trimmed_slot_id}.runtime-save.json")))
}

fn current_dev_timestamp() -> String {
    let unix_seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    format!("unix-seconds:{unix_seconds}")
}

fn native_preview_binary_name() -> &'static str {
    if cfg!(windows) {
        "tiles-native-preview.exe"
    } else {
        "tiles-native-preview"
    }
}

fn native_preview_sidecar_name() -> &'static str {
    NATIVE_PREVIEW_SIDECAR_NAME
}

fn native_preview_sidecar_external_bin() -> &'static str {
    NATIVE_PREVIEW_SIDECAR_EXTERNAL_BIN
}

#[cfg(test)]
fn native_preview_sidecar_binary_name(target_triple: &str) -> String {
    let extension = if target_triple.contains("windows") {
        ".exe"
    } else {
        ""
    };

    format!(
        "{}-{}{}",
        native_preview_sidecar_name(),
        target_triple,
        extension
    )
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            engine_status,
            sample_scene,
            validate_scene,
            handle_transform_gizmo_pointer_event,
            preview_auto_tile_brush_stroke,
            sample_menu_settings,
            validate_menu_settings,
            list_project_templates,
            create_project_from_template,
            preview_sprite_asset_import,
            persist_sprite_asset_import,
            persist_batch_sprite_asset_import,
            list_project_history,
            restore_project_history_entry,
            list_runtime_save_slots,
            save_runtime_snapshot,
            load_runtime_snapshot,
            delete_runtime_save_slot,
            reset_runtime_save_slots,
            launch_native_playtest,
            launch_native_preview
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Tiles Engine desktop app");
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG_2X3_HEADER: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x03, 0x08, 0x06, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00,
    ];

    #[test]
    fn workspace_root_resolves_from_tauri_manifest_dir() {
        let manifest_dir = Path::new("repo")
            .join("apps")
            .join("desktop")
            .join("src-tauri");

        assert_eq!(
            workspace_root_from_manifest(&manifest_dir),
            PathBuf::from("repo")
        );
    }

    #[test]
    fn native_preview_binary_path_targets_workspace_debug_binary() {
        let path = native_preview_binary_path(Path::new("repo"));

        assert!(path.ends_with(
            Path::new("target")
                .join("debug")
                .join(native_preview_binary_name())
        ));
    }

    #[test]
    fn native_preview_launch_strategy_tracks_build_profile() {
        assert_eq!(
            native_preview_launch_strategy(),
            NativePreviewLaunchStrategy::DevelopmentBinary
        );
    }

    #[test]
    fn native_preview_sidecar_config_uses_tauri_external_bin_name() {
        assert_eq!(native_preview_sidecar_name(), "tiles-native-preview");
        assert_eq!(
            native_preview_sidecar_external_bin(),
            "binaries/tiles-native-preview"
        );
    }

    #[test]
    fn native_preview_sidecar_binary_names_use_target_triple_suffix() {
        assert_eq!(
            native_preview_sidecar_binary_name("x86_64-pc-windows-msvc"),
            "tiles-native-preview-x86_64-pc-windows-msvc.exe"
        );
        assert_eq!(
            native_preview_sidecar_binary_name("aarch64-apple-darwin"),
            "tiles-native-preview-aarch64-apple-darwin"
        );
        assert_eq!(
            native_preview_sidecar_binary_name("x86_64-unknown-linux-gnu"),
            "tiles-native-preview-x86_64-unknown-linux-gnu"
        );
    }

    #[test]
    fn transform_gizmo_pointer_down_selects_scene_entity_and_sets_active_handle() {
        let request = transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.0, 5.0],
        );

        let result = handle_transform_gizmo_pointer_event(request)
            .expect("pointer down should update transform state");

        assert_eq!(result.selected_entity_id.as_deref(), Some("entity.player"));
        assert_eq!(
            result.state.active_handle,
            Some(TransformGizmoHandle::MoveFree)
        );
        assert_eq!(
            result
                .selection_hit
                .primary_hit
                .as_ref()
                .map(|hit| hit.item_id.as_str()),
            Some("entity.player")
        );
    }

    #[test]
    fn transform_gizmo_pointer_cancel_clears_active_state() {
        let down = handle_transform_gizmo_pointer_event(transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.0, 5.0],
        ))
        .expect("pointer down should update transform state");
        let mut cancel = transform_pointer_request(
            TransformGizmoPointerPhase::Cancel,
            "entity.player",
            [4.0, 5.0],
        );
        cancel.state = Some(down.state);

        let result = handle_transform_gizmo_pointer_event(cancel)
            .expect("cancel should update transform state");

        assert_eq!(result.state.active_handle, None);
        assert!(result.status_message.contains("Transform drag cancelled"));
    }

    #[test]
    fn transform_gizmo_drag_applies_move_to_scene_data() {
        let down = handle_transform_gizmo_pointer_event(transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.0, 5.0],
        ))
        .expect("pointer down should start transform drag");
        let mut drag = transform_pointer_request(
            TransformGizmoPointerPhase::Drag,
            "entity.player",
            [5.25, 5.5],
        );
        drag.scene = down.scene;
        drag.state = Some(down.state);
        drag.drag_session = down.drag_session;

        let result =
            handle_transform_gizmo_pointer_event(drag).expect("drag should apply transform");
        let player = result
            .scene
            .entities
            .iter()
            .find(|entity| entity.id == "entity.player")
            .expect("player should exist");

        assert!(result.transform_applied);
        assert_eq!(player.position.x, 5.25);
        assert_eq!(player.position.y, 5.5);
        assert!(result.status_message.contains("Applied move"));
    }

    #[test]
    fn transform_gizmo_drag_applies_snap_and_axis_lock_to_move() {
        let down = handle_transform_gizmo_pointer_event(transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.0, 5.0],
        ))
        .expect("pointer down should start transform drag");
        let mut drag = transform_pointer_request(
            TransformGizmoPointerPhase::Drag,
            "entity.player",
            [5.6, 6.2],
        );
        drag.scene = down.scene;
        drag.state = Some(down.state);
        drag.drag_session = down.drag_session;
        drag.snapping = TransformGizmoSnapState::grid_and_angle(1.0, 15.0);
        drag.keyboard_modifiers = TransformGizmoKeyboardModifiers {
            snap: true,
            axis_lock: Some(MoveGizmoAxis::X),
        };

        let result =
            handle_transform_gizmo_pointer_event(drag).expect("drag should apply snapped move");
        let player = result
            .scene
            .entities
            .iter()
            .find(|entity| entity.id == "entity.player")
            .expect("player should exist");

        assert_eq!(player.position.x, 6.0);
        assert_eq!(player.position.y, 5.0);
    }

    #[test]
    fn transform_gizmo_cancel_restores_original_scene_transform() {
        let down = handle_transform_gizmo_pointer_event(transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.0, 5.0],
        ))
        .expect("pointer down should start transform drag");
        let mut drag = transform_pointer_request(
            TransformGizmoPointerPhase::Drag,
            "entity.player",
            [5.0, 5.0],
        );
        drag.scene = down.scene;
        drag.state = Some(down.state);
        drag.drag_session = down.drag_session;
        let dragged =
            handle_transform_gizmo_pointer_event(drag).expect("drag should apply transform");
        let mut cancel = transform_pointer_request(
            TransformGizmoPointerPhase::Cancel,
            "entity.player",
            [5.0, 5.0],
        );
        cancel.scene = dragged.scene;
        cancel.state = Some(dragged.state);
        cancel.drag_session = dragged.drag_session;

        let result =
            handle_transform_gizmo_pointer_event(cancel).expect("cancel should restore transform");
        let player = result
            .scene
            .entities
            .iter()
            .find(|entity| entity.id == "entity.player")
            .expect("player should exist");

        assert_eq!(player.position.x, 4.0);
        assert_eq!(player.position.y, 5.0);
        assert_eq!(player.transform, SceneTransform::default());
        assert_eq!(result.drag_session, None);
    }

    #[test]
    fn transform_gizmo_drag_applies_rotation_and_scale_metadata() {
        let rotate_down = handle_transform_gizmo_pointer_event(transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.0, 6.22],
        ))
        .expect("rotate pointer down should start transform drag");
        let mut rotate_drag = transform_pointer_request(
            TransformGizmoPointerPhase::Drag,
            "entity.player",
            [5.22, 5.0],
        );
        rotate_drag.scene = rotate_down.scene;
        rotate_drag.state = Some(rotate_down.state);
        rotate_drag.drag_session = rotate_down.drag_session;
        rotate_drag.snapping = TransformGizmoSnapState::grid_and_angle(1.0, 15.0);
        rotate_drag.keyboard_modifiers = TransformGizmoKeyboardModifiers {
            snap: true,
            axis_lock: None,
        };

        let rotated =
            handle_transform_gizmo_pointer_event(rotate_drag).expect("drag should rotate entity");
        let rotated_player = rotated
            .scene
            .entities
            .iter()
            .find(|entity| entity.id == "entity.player")
            .expect("player should exist");
        assert_eq!(rotated_player.transform.rotation_degrees, -90.0);

        let scale_down = handle_transform_gizmo_pointer_event(transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [4.5, 5.5],
        ))
        .expect("scale pointer down should start transform drag");
        let mut scale_drag = transform_pointer_request(
            TransformGizmoPointerPhase::Drag,
            "entity.player",
            [5.0, 6.0],
        );
        scale_drag.scene = scale_down.scene;
        scale_drag.state = Some(scale_down.state);
        scale_drag.drag_session = scale_down.drag_session;

        let scaled =
            handle_transform_gizmo_pointer_event(scale_drag).expect("drag should scale entity");
        let scaled_player = scaled
            .scene
            .entities
            .iter()
            .find(|entity| entity.id == "entity.player")
            .expect("player should exist");
        assert_eq!(scaled_player.transform.scale.x, 2.0);
        assert_eq!(scaled_player.transform.scale.y, 2.0);
    }

    #[test]
    fn transform_gizmo_pointer_passes_snap_and_axis_lock_modifiers() {
        let mut request = transform_pointer_request(
            TransformGizmoPointerPhase::PointerDown,
            "entity.player",
            [5.0, 5.0],
        );
        request.snapping = TransformGizmoSnapState::grid_and_angle(0.5, 15.0);
        request.keyboard_modifiers = TransformGizmoKeyboardModifiers {
            snap: true,
            axis_lock: Some(MoveGizmoAxis::X),
        };

        let result = handle_transform_gizmo_pointer_event(request)
            .expect("modifiers should update transform state");

        assert_eq!(
            result.state.active_handle,
            Some(TransformGizmoHandle::MoveX)
        );
        assert!(result.state.keyboard_modifiers.snap);
        assert_eq!(
            result.state.keyboard_modifiers.axis_lock,
            Some(MoveGizmoAxis::X)
        );
        assert!(result.status_message.contains("Axis lock X"));
    }

    #[test]
    fn playtest_snapshot_cache_root_uses_system_temp_dir() {
        let path = playtest_snapshot_cache_root();

        assert!(path.starts_with(std::env::temp_dir()));
        assert!(path.ends_with(Path::new("tiles-engine").join("playtest-snapshots")));
    }

    #[test]
    fn runtime_save_storage_path_targets_project_scoped_playtest_saves() {
        let path = runtime_save_storage_path(Path::new("repo"));

        assert!(!path.starts_with(Path::new("repo")));
        assert!(path.ends_with(Path::new("playtest-saves").join(PLAYTEST_SAVE_PROJECT_ID)));
    }

    #[test]
    fn save_slot_path_rejects_empty_or_path_like_ids() {
        assert!(matches!(
            save_slot_path(Path::new("repo"), ""),
            Err(SaveSlotError::InvalidSlotId { .. })
        ));
        assert!(matches!(
            save_slot_path(Path::new("repo"), "../slot-1"),
            Err(SaveSlotError::InvalidSlotId { .. })
        ));
        assert!(matches!(
            save_slot_path(Path::new("repo"), " slot-1 "),
            Err(SaveSlotError::InvalidSlotId { .. })
        ));
        assert!(matches!(
            save_slot_path(Path::new("repo"), "slot.1"),
            Err(SaveSlotError::InvalidSlotId { .. })
        ));
    }

    #[test]
    fn missing_runtime_save_slot_reports_empty_metadata() {
        let slot = save_slot_metadata(Path::new("__missing_tiles_saves__"), "slot-1")
            .expect("missing slot should still return metadata");

        assert_eq!(slot.slot_id, "slot-1");
        assert!(!slot.exists);
        assert!(slot.snapshot_id.is_none());
        assert!(slot.invalid_reason.is_none());
    }

    #[test]
    fn runtime_save_slot_round_trip_uses_snapshot_data() {
        let storage_path =
            std::env::temp_dir().join(format!("tiles-engine-save-ui-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&storage_path);

        let saved = save_runtime_snapshot_to(&storage_path, "slot-1")
            .expect("runtime snapshot should save");
        let loaded = load_runtime_snapshot_from(&storage_path, "slot-1")
            .expect("runtime snapshot should load");
        let _ = fs::remove_dir_all(&storage_path);

        assert!(saved.ok);
        assert!(loaded.ok);
        assert!(saved.slot.exists);
        assert_eq!(saved.slot.snapshot_id.as_deref(), Some("save.dev.slot-1"));
        assert_eq!(
            loaded.slot.player_entity_id.as_deref(),
            Some("entity.player")
        );
        assert_eq!(loaded.slot.active_map_id.as_deref(), Some("map.village"));
    }

    #[test]
    fn list_runtime_save_slots_includes_project_saves_and_invalid_metadata() {
        let storage_path = std::env::temp_dir().join(format!(
            "tiles-engine-save-list-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&storage_path);

        save_runtime_snapshot_to(&storage_path, "slot-4").expect("extra slot should save");
        fs::write(
            storage_path.join("slot-5.runtime-save.json"),
            b"{ invalid json",
        )
        .expect("invalid save should write");
        let list = list_runtime_save_slots_from(&storage_path).expect("slots should list");
        let _ = fs::remove_dir_all(&storage_path);

        assert_eq!(list.storage_profile, "playtest");
        assert!(list.slots.iter().any(|slot| slot.slot_id == "slot-1"));
        assert!(list
            .slots
            .iter()
            .any(|slot| slot.slot_id == "slot-4" && slot.exists));
        assert!(list
            .slots
            .iter()
            .any(|slot| slot.slot_id == "slot-5" && slot.invalid_reason.is_some()));
    }

    #[test]
    fn delete_runtime_save_slot_removes_selected_file() {
        let storage_path = std::env::temp_dir().join(format!(
            "tiles-engine-save-delete-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&storage_path);

        save_runtime_snapshot_to(&storage_path, "slot-2").expect("slot should save");
        let deleted =
            delete_runtime_save_slot_from(&storage_path, "slot-2").expect("slot should delete");
        let _ = fs::remove_dir_all(&storage_path);

        assert!(deleted.ok);
        assert!(!deleted.slot.exists);
        assert!(deleted.message.contains("Deleted playtest save"));
    }

    #[test]
    fn delete_runtime_save_slot_removes_invalid_save_file() {
        let storage_path = std::env::temp_dir().join(format!(
            "tiles-engine-save-delete-invalid-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&storage_path);
        fs::create_dir_all(&storage_path).expect("storage root should be created");
        let invalid_path = storage_path.join("slot-7.runtime-save.json");
        fs::write(&invalid_path, b"{ invalid json").expect("invalid save should write");

        let deleted =
            delete_runtime_save_slot_from(&storage_path, "slot-7").expect("slot should delete");
        let _ = fs::remove_dir_all(&storage_path);

        assert!(deleted.ok);
        assert!(!deleted.slot.exists);
        assert!(deleted.slot.invalid_reason.is_none());
        assert!(deleted.message.contains("Deleted playtest save"));
    }

    #[test]
    fn reset_runtime_save_slots_removes_project_save_files() {
        let storage_path = std::env::temp_dir().join(format!(
            "tiles-engine-save-reset-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&storage_path);

        save_runtime_snapshot_to(&storage_path, "slot-1").expect("slot 1 should save");
        save_runtime_snapshot_to(&storage_path, "slot-9").expect("slot 9 should save");
        fs::write(storage_path.join("notes.txt"), b"keep").expect("note should write");
        let reset = reset_runtime_save_slots_from(&storage_path).expect("slots should reset");
        let note_still_exists = storage_path.join("notes.txt").is_file();
        let _ = fs::remove_dir_all(&storage_path);

        assert!(reset.ok);
        assert_eq!(reset.deleted_count, 2);
        assert!(note_still_exists);
        assert!(reset.slot_list.slots.iter().all(|slot| !slot.exists));
    }

    #[test]
    fn playtest_runtime_save_storage_writes_outside_project_folder() {
        let project_id = format!("save-storage-test-{}", std::process::id());
        let cache_root = std::env::temp_dir().join(&project_id);
        let adapter = RuntimeSaveStorageAdapter::playtest_for_platform(
            RuntimeSavePlatform::Linux,
            &cache_root,
            &project_id,
        )
        .expect("playtest adapter should resolve");
        let storage_path = adapter.root().to_path_buf();
        let _ = fs::remove_dir_all(&cache_root);

        let saved = save_runtime_snapshot_to(&storage_path, "slot-1")
            .expect("playtest runtime snapshot should save");
        let loaded = load_runtime_snapshot_from(&storage_path, "slot-1")
            .expect("playtest runtime snapshot should load");
        let _ = fs::remove_dir_all(&cache_root);

        assert!(saved.ok);
        assert!(loaded.ok);
        assert!(storage_path.starts_with(&cache_root));
        assert!(!storage_path.starts_with(Path::new("repo")));
        assert!(storage_path.ends_with(
            Path::new("tiles-engine")
                .join("playtest-saves")
                .join(project_id)
        ));
        assert_eq!(loaded.slot.active_map_id.as_deref(), Some("map.village"));
    }

    #[test]
    fn sample_menu_settings_command_returns_valid_document() {
        let document = sample_menu_settings();

        document
            .validate()
            .expect("desktop menu/settings sample should validate");
        assert!(document.menus.iter().any(|menu| menu.id == "menu.title"));
        assert!(document.menus.iter().any(|menu| menu.id == "menu.pause"));
    }

    #[test]
    fn preview_auto_tile_brush_stroke_command_returns_changed_cells() {
        let preview = preview_auto_tile_brush_stroke(
            tiles_core::sample_village_map(),
            tiles_core::sample_starter_terrain_auto_tile_rules(),
            AutoTileBrushStroke {
                layer_id: "terrain".to_string(),
                terrain_id: "water".to_string(),
                cells: vec![tiles_core::GridPoint { column: 1, row: 1 }],
            },
        )
        .expect("auto-tile brush stroke preview should apply");

        assert!(preview
            .paint
            .changed_cells
            .iter()
            .any(|cell| cell.tile_id == "water"));
        assert!(preview
            .paint
            .changed_cells
            .iter()
            .any(|cell| cell.tile_id == "grass.edge.water.north"));
        assert!(preview
            .map
            .placements
            .iter()
            .any(|placement| placement.id.starts_with("autotile.terrain.")));
    }

    #[test]
    fn validate_menu_settings_reports_sample_counts() {
        let document = sample_menu_settings();
        let validation = validate_menu_settings(document);

        assert!(validation.valid);
        assert_eq!(validation.menu_count, 3);
        assert_eq!(validation.action_count, 6);
        assert_eq!(validation.setting_count, 5);
    }

    #[test]
    fn validate_menu_settings_surfaces_schema_errors() {
        let mut document = sample_menu_settings();
        document.actions[0].id.clear();

        let validation = validate_menu_settings(document);

        assert!(!validation.valid);
        assert!(validation.message.contains("action"));
    }

    #[test]
    fn project_template_catalog_exposes_top_down_choices() {
        let templates = list_project_templates();

        assert_eq!(templates.len(), 2);
        assert!(templates.iter().any(|template| template.starter_content));
        assert!(templates.iter().any(|template| !template.starter_content));
        assert!(templates
            .iter()
            .all(|template| template.sprite_image_format == "png"));
    }

    #[test]
    fn create_empty_project_template_writes_manifest_and_registry() {
        let project_root = temp_workspace_root("template-empty");
        let result = create_project_from_template(DesktopProjectTemplateCreateRequest {
            project_root: project_root.display().to_string(),
            project_id: "empty-template-test".to_string(),
            project_name: "Empty Template Test".to_string(),
            template_id: tiles_core::TOP_DOWN_ADVENTURE_EMPTY_TEMPLATE_ID.to_string(),
        });
        let loaded = load_project(&project_root).expect("project should load");
        let history_path = result.history_path.as_ref().map(PathBuf::from);
        let _ = fs::remove_dir_all(&project_root);

        assert!(result.ok, "{}", result.message);
        assert_eq!(result.asset_count, 0);
        assert!(result.created_paths.contains(&MANIFEST_FILE.to_string()));
        assert!(result
            .created_paths
            .contains(&ASSET_REGISTRY_FILE.to_string()));
        assert!(loaded.manifest.template.is_some());
        assert_eq!(loaded.manifest.project.game_type_targets.len(), 1);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn create_starter_project_template_writes_project_local_content() {
        let project_root = temp_workspace_root("template-starter");
        let result = create_project_from_template(DesktopProjectTemplateCreateRequest {
            project_root: project_root.display().to_string(),
            project_id: "starter-template-test".to_string(),
            project_name: "Starter Template Test".to_string(),
            template_id: tiles_core::TOP_DOWN_ADVENTURE_STARTER_TEMPLATE_ID.to_string(),
        });
        let loaded = load_project(&project_root).expect("project should load");
        let world_path = project_root
            .join("worlds")
            .join("top-down-starter.world.json");
        let hero_png_path = project_root
            .join(ASSETS_DIR)
            .join("generated")
            .join("placeholder-hero.png");
        let (history_path, history) = read_history_document(&result.history_path);

        assert!(result.ok, "{}", result.message);
        assert!(result.asset_count > 0);
        assert!(result
            .created_paths
            .iter()
            .any(|path| path == "worlds/top-down-starter.world.json"));
        assert!(world_path.is_file());
        assert!(hero_png_path.is_file());
        assert_eq!(
            loaded
                .manifest
                .template
                .as_ref()
                .map(|template| template.starter_content),
            Some(true)
        );
        assert!(history_path.is_file());
        assert!(!project_root
            .join(tiles_core::PROJECT_HISTORY_DOCUMENT_FILE_NAME)
            .exists());
        assert!(history
            .entries
            .iter()
            .any(|entry| entry.action_kind == ProjectHistoryActionKind::ProjectCreated));
        assert!(history.entries.iter().any(|entry| {
            entry
                .changed_files
                .iter()
                .any(|file| file.content_kind == ProjectHistoryFileContentKind::Png)
        }));
        let _ = fs::remove_dir_all(&project_root);
        cleanup_history_document(&history_path);
    }

    #[test]
    fn project_history_list_returns_created_project_entry() {
        let project_root = temp_workspace_root("history-list-project");
        let result = create_project_from_template(DesktopProjectTemplateCreateRequest {
            project_root: project_root.display().to_string(),
            project_id: "history-list-project".to_string(),
            project_name: "History List Project".to_string(),
            template_id: tiles_core::TOP_DOWN_ADVENTURE_STARTER_TEMPLATE_ID.to_string(),
        });

        let list = list_project_history(ProjectHistoryListRequest {
            project_root: project_root.display().to_string(),
        });
        let history_path = list.history_path.as_ref().map(PathBuf::from);

        assert!(result.ok, "{}", result.message);
        assert!(list.ok, "{}", list.message);
        assert_eq!(list.project_root, project_root.display().to_string());
        assert_eq!(list.entries.len(), 1);
        assert!(list.entries[0].restore_available);
        assert_eq!(list.entries[0].action_kind, "projectCreated");
        assert!(list.entries[0]
            .affected_files
            .iter()
            .any(|path| path.ends_with("placeholder-hero.png")));
        assert!(!project_root
            .join(tiles_core::PROJECT_HISTORY_DOCUMENT_FILE_NAME)
            .exists());

        let _ = fs::remove_dir_all(&project_root);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn project_history_restore_creates_copy_without_overwriting_project() {
        let project_root = temp_workspace_root("history-restore-project");
        let recovery_root = temp_workspace_root("history-restore-recovery");
        let _ = fs::remove_dir_all(&recovery_root);
        let result = create_project_from_template(DesktopProjectTemplateCreateRequest {
            project_root: project_root.display().to_string(),
            project_id: "history-restore-project".to_string(),
            project_name: "History Restore Project".to_string(),
            template_id: tiles_core::TOP_DOWN_ADVENTURE_STARTER_TEMPLATE_ID.to_string(),
        });
        let list = list_project_history(ProjectHistoryListRequest {
            project_root: project_root.display().to_string(),
        });
        let entry = list
            .entries
            .iter()
            .find(|entry| entry.restore_available)
            .expect("created project history entry should be restorable");

        let restore = restore_project_history_entry(ProjectHistoryRestoreRequest {
            project_root: project_root.display().to_string(),
            entry_id: entry.id.clone(),
            recovery_root: Some(recovery_root.display().to_string()),
        });
        let recovered = load_project(&recovery_root).expect("recovery copy should load");
        let history_path = list.history_path.as_ref().map(PathBuf::from);

        assert!(result.ok, "{}", result.message);
        assert!(list.ok, "{}", list.message);
        assert!(restore.ok, "{}", restore.message);
        assert!(restore.restored_file_count > 0);
        assert_eq!(
            restore.recovery_root.as_deref(),
            Some(recovery_root.to_str().expect("temp path should be UTF-8"))
        );
        assert!(project_root.join(MANIFEST_FILE).is_file());
        assert!(project_root
            .join(ASSETS_DIR)
            .join("generated")
            .join("placeholder-hero.png")
            .is_file());
        assert!(recovery_root.join(MANIFEST_FILE).is_file());
        assert!(recovery_root
            .join(ASSETS_DIR)
            .join("generated")
            .join("placeholder-hero.png")
            .is_file());
        assert_eq!(recovered.manifest.project.id, "history-restore-project");

        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&recovery_root);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn project_history_restore_reports_missing_snapshot_as_recoverable_error() {
        let project_root = temp_workspace_root("history-missing-snapshot-project");
        let recovery_root = temp_workspace_root("history-missing-snapshot-recovery");
        let _ = fs::remove_dir_all(&recovery_root);
        let result = create_project_from_template(DesktopProjectTemplateCreateRequest {
            project_root: project_root.display().to_string(),
            project_id: "history-missing-snapshot-project".to_string(),
            project_name: "History Missing Snapshot Project".to_string(),
            template_id: tiles_core::TOP_DOWN_ADVENTURE_STARTER_TEMPLATE_ID.to_string(),
        });
        let list = list_project_history(ProjectHistoryListRequest {
            project_root: project_root.display().to_string(),
        });
        let history_path = list
            .history_path
            .as_ref()
            .map(PathBuf::from)
            .expect("history path should be returned");
        let history_root = history_path
            .parent()
            .expect("history path should have parent")
            .to_path_buf();
        let history = read_history_document(&Some(history_path.display().to_string())).1;
        let entry = history
            .entries
            .iter()
            .find(|entry| entry.storage.snapshot_path.is_some())
            .expect("history should include a snapshot entry");
        let snapshot_path = entry
            .storage
            .snapshot_path
            .as_deref()
            .expect("snapshot path should exist");
        fs::remove_dir_all(history_root.join(snapshot_path))
            .expect("snapshot artifact should be removable");

        let restore = restore_project_history_entry(ProjectHistoryRestoreRequest {
            project_root: project_root.display().to_string(),
            entry_id: entry.id.clone(),
            recovery_root: Some(recovery_root.display().to_string()),
        });

        assert!(result.ok, "{}", result.message);
        assert!(list.ok, "{}", list.message);
        assert!(!restore.ok);
        assert!(restore.message.contains("missing"));
        assert!(!recovery_root.exists());

        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&recovery_root);
        cleanup_history_document(&history_path);
    }

    #[test]
    fn create_project_template_rejects_non_empty_folder() {
        let project_root = temp_workspace_root("template-existing");
        write_fixture(&project_root.join("keep.txt"), b"existing");

        let result = create_project_from_template(DesktopProjectTemplateCreateRequest {
            project_root: project_root.display().to_string(),
            project_id: "existing-template-test".to_string(),
            project_name: "Existing Template Test".to_string(),
            template_id: tiles_core::TOP_DOWN_ADVENTURE_EMPTY_TEMPLATE_ID.to_string(),
        });
        let _ = fs::remove_dir_all(&project_root);

        assert!(!result.ok);
        assert!(result.message.contains("already contains files"));
    }

    #[test]
    fn sprite_asset_import_loads_png_metadata_and_registry_entry() {
        let project_root = temp_workspace_root("sprite-import-ok");
        let image_path = project_root.join("assets").join("sprites").join("hero.png");
        write_fixture(&image_path, PNG_2X3_HEADER);

        let result = preview_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: "assets/sprites/hero.png".to_string(),
            target_path: None,
        });
        let _ = fs::remove_dir_all(&project_root);

        assert!(result.ok);
        assert_eq!(
            result.metadata.as_ref().map(|metadata| metadata.size.width),
            Some(2)
        );
        assert_eq!(
            result
                .metadata
                .as_ref()
                .map(|metadata| metadata.size.height),
            Some(3)
        );
        assert_eq!(
            result
                .registry_entry
                .as_ref()
                .map(|entry| entry.source.as_str()),
            Some("assets/sprites/hero.png")
        );
    }

    #[test]
    fn sprite_asset_import_reports_project_relative_path_errors() {
        let project_root = temp_workspace_root("sprite-import-parent-path");
        let result = preview_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: "../hero.png".to_string(),
            target_path: None,
        });
        let _ = fs::remove_dir_all(&project_root);

        assert!(!result.ok);
        assert!(result.message.contains("must not contain parent directory"));
        assert!(result.metadata.is_none());
        assert!(result.registry_entry.is_none());
    }

    #[test]
    fn persistent_sprite_import_copies_file_and_updates_project_registry() {
        let project_root = temp_workspace_root("sprite-import-persist-project");
        let source_root = temp_workspace_root("sprite-import-persist-source");
        let source_path = source_root.join("hero.png");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let result = persist_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: source_path.display().to_string(),
            target_path: Some("assets/sprites/hero.png".to_string()),
        });
        let loaded = load_project(&project_root).expect("project should reload");
        let (history_path, history) = read_history_document(&result.history_path);

        assert!(result.ok, "{}", result.message);
        assert_eq!(
            result.copied_path.as_deref(),
            Some("assets/sprites/hero.png")
        );
        assert_eq!(loaded.asset_registry.assets.len(), 1);
        let entry = &loaded.asset_registry.assets[0];
        assert_eq!(entry.id, "sprite.hero");
        assert_eq!(entry.source, "assets/sprites/hero.png");
        assert!(entry
            .content_hash
            .as_deref()
            .is_some_and(|hash| hash.starts_with("fnv1a64:")));
        assert_eq!(entry.license_status, AssetLicenseStatus::Incomplete);
        assert_eq!(
            entry
                .sprite_source
                .as_ref()
                .and_then(|source| source.frames.first())
                .map(|frame| (frame.rect.width, frame.rect.height)),
            Some((2, 3))
        );
        assert!(history_path.is_file());
        assert!(!project_root
            .join(tiles_core::PROJECT_HISTORY_DOCUMENT_FILE_NAME)
            .exists());
        assert_eq!(history.entries.len(), 1);
        assert_eq!(
            history.entries[0].action_kind,
            ProjectHistoryActionKind::Import
        );
        assert!(history.entries[0]
            .changed_files
            .iter()
            .any(|file| file.path == "assets/sprites/hero.png"
                && file.content_kind == ProjectHistoryFileContentKind::Png));
        let history_json = fs::read_to_string(&history_path).expect("history should be readable");
        assert!(!history_json.contains(&source_root.display().to_string()));
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        cleanup_history_document(&history_path);
    }

    #[test]
    fn persistent_sprite_import_rejects_unsupported_source_extension() {
        let project_root = temp_workspace_root("sprite-import-unsupported-project");
        let source_root = temp_workspace_root("sprite-import-unsupported-source");
        let source_path = source_root.join("hero.gif");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let result = persist_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: source_path.display().to_string(),
            target_path: Some("assets/sprites/hero.png".to_string()),
        });
        let loaded = load_project(&project_root).expect("project should reload");

        assert!(!result.ok);
        assert!(result.message.contains("unsupported format"));
        assert_eq!(loaded.asset_registry.assets.len(), 0);
        assert!(!project_root.join("assets/sprites/hero.png").exists());
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
    }

    #[test]
    fn persistent_sprite_import_rejects_existing_target_file() {
        let project_root = temp_workspace_root("sprite-import-target-collision-project");
        let source_root = temp_workspace_root("sprite-import-target-collision-source");
        let source_path = source_root.join("hero.png");
        let target_path = project_root.join("assets").join("sprites").join("hero.png");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);
        write_fixture(&target_path, b"existing");

        let result = persist_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: source_path.display().to_string(),
            target_path: Some("assets/sprites/hero.png".to_string()),
        });
        let loaded = load_project(&project_root).expect("project should reload");

        assert!(!result.ok);
        assert!(result.message.contains("already exists"));
        assert_eq!(loaded.asset_registry.assets.len(), 0);
        assert_eq!(
            fs::read_to_string(&target_path).expect("existing target should remain readable"),
            "existing"
        );
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
    }

    #[test]
    fn project_history_restore_rejects_delta_entry_with_recoverable_error() {
        let project_root = temp_workspace_root("history-delta-project");
        let source_root = temp_workspace_root("history-delta-source");
        let recovery_root = temp_workspace_root("history-delta-recovery");
        let source_path = source_root.join("hero.png");
        let project =
            tiles_core::TilesProject::starter("history-delta-project", "History Delta Project");
        let _ = fs::remove_dir_all(&recovery_root);
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let import = persist_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: source_path.display().to_string(),
            target_path: Some("assets/sprites/hero.png".to_string()),
        });
        let list = list_project_history(ProjectHistoryListRequest {
            project_root: project_root.display().to_string(),
        });
        let entry = list
            .entries
            .iter()
            .find(|entry| entry.storage_kind == "delta")
            .expect("sprite import should record a delta history entry");

        let restore = restore_project_history_entry(ProjectHistoryRestoreRequest {
            project_root: project_root.display().to_string(),
            entry_id: entry.id.clone(),
            recovery_root: Some(recovery_root.display().to_string()),
        });
        let history_path = import.history_path.as_ref().map(PathBuf::from);

        assert!(import.ok, "{}", import.message);
        assert!(list.ok, "{}", list.message);
        assert!(!entry.restore_available);
        assert!(entry
            .invalid_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("Delta-only")));
        assert!(!restore.ok);
        assert!(restore.message.contains("full-snapshot"));
        assert!(!recovery_root.exists());

        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        let _ = fs::remove_dir_all(&recovery_root);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn persistent_sprite_import_rejects_duplicate_asset_ids() {
        let project_root = temp_workspace_root("sprite-import-duplicate-project");
        let source_root = temp_workspace_root("sprite-import-duplicate-source");
        let source_path = source_root.join("hero.png");
        let mut project = tiles_core::TilesProject::starter("test-project", "Test Project");
        project.asset_registry.assets.push(AssetRegistryEntry::new(
            "sprite.hero",
            "Hero",
            AssetKind::Sprite,
            "assets/sprites/hero.png",
            Vec::new(),
        ));
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let result = persist_sprite_asset_import(SpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            asset_id: "sprite.hero".to_string(),
            name: "Hero".to_string(),
            source_path: source_path.display().to_string(),
            target_path: Some("assets/sprites/hero-copy.png".to_string()),
        });
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);

        assert!(!result.ok);
        assert!(result.message.contains("already exists"));
    }

    #[test]
    fn batch_sprite_import_keeps_successes_when_later_items_fail() {
        let project_root = temp_workspace_root("sprite-import-batch-partial-project");
        let source_root = temp_workspace_root("sprite-import-batch-partial-source");
        let source_path = source_root.join("hero.png");
        let missing_path = source_root.join("missing.png");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let result = persist_batch_sprite_asset_import(BatchSpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            imports: vec![
                BatchSpriteAssetImportItem {
                    asset_id: None,
                    name: None,
                    source_path: source_path.display().to_string(),
                    target_path: Some("assets/sprites/hero.png".to_string()),
                },
                BatchSpriteAssetImportItem {
                    asset_id: Some("sprite.missing".to_string()),
                    name: Some("Missing".to_string()),
                    source_path: missing_path.display().to_string(),
                    target_path: Some("assets/sprites/missing.png".to_string()),
                },
            ],
            defaults: None,
        });
        let loaded = load_project(&project_root).expect("project should reload");
        let (history_path, history) = read_history_document(&result.history_path);

        assert!(!result.ok);
        assert_eq!(result.imported_count, 1);
        assert_eq!(result.failed_count, 1);
        assert!(result.warning_count >= 1);
        assert_eq!(result.results.len(), 2);
        assert!(result.results[0].ok, "{}", result.results[0].message);
        assert_eq!(result.results[0].asset_id, "sprite.hero");
        assert!(result.results[0]
            .warnings
            .iter()
            .any(|warning| warning.contains("License metadata is incomplete")));
        assert!(!result.results[1].ok);
        assert!(result.results[1].message.contains("does not exist"));
        assert_eq!(loaded.asset_registry.assets.len(), 1);
        loaded
            .asset_registry
            .validate()
            .expect("partial batch import should leave registry valid");
        assert_eq!(loaded.asset_registry.assets[0].id, "sprite.hero");
        assert_eq!(history.entries.len(), 1);
        assert!(history.entries[0]
            .summary
            .contains("Imported 1 sprite assets"));
        assert!(history.entries[0]
            .changed_files
            .iter()
            .any(|file| file.path == "assets/sprites/hero.png"
                && file.content_kind == ProjectHistoryFileContentKind::Png));
        assert!(!project_root
            .join(tiles_core::PROJECT_HISTORY_DOCUMENT_FILE_NAME)
            .exists());
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        cleanup_history_document(&history_path);
    }

    #[test]
    fn batch_sprite_import_coalesces_successes_into_one_history_entry() {
        let project_root = temp_workspace_root("sprite-import-batch-coalesced-project");
        let source_root = temp_workspace_root("sprite-import-batch-coalesced-source");
        let hero_source_path = source_root.join("hero.png");
        let villain_source_path = source_root.join("villain.png");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&hero_source_path, PNG_2X3_HEADER);
        write_fixture(&villain_source_path, PNG_2X3_HEADER);

        let result = persist_batch_sprite_asset_import(BatchSpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            imports: vec![
                BatchSpriteAssetImportItem {
                    asset_id: Some("sprite.hero".to_string()),
                    name: Some("Hero".to_string()),
                    source_path: hero_source_path.display().to_string(),
                    target_path: Some("assets/sprites/hero.png".to_string()),
                },
                BatchSpriteAssetImportItem {
                    asset_id: Some("sprite.villain".to_string()),
                    name: Some("Villain".to_string()),
                    source_path: villain_source_path.display().to_string(),
                    target_path: Some("assets/sprites/villain.png".to_string()),
                },
            ],
            defaults: None,
        });
        let (history_path, history) = read_history_document(&result.history_path);
        let entry = history
            .entries
            .first()
            .expect("batch import should create one history entry");
        let history_json = fs::read_to_string(&history_path).expect("history should be readable");

        assert!(result.ok, "{}", result.message);
        assert_eq!(result.imported_count, 2);
        assert_eq!(result.failed_count, 0);
        assert_eq!(history.entries.len(), 1);
        assert_eq!(entry.action_kind, ProjectHistoryActionKind::Import);
        assert_eq!(entry.storage.kind, ProjectHistoryEntryStorageKind::Delta);
        assert!(entry.tags.iter().any(|tag| tag == "batch"));
        assert!(entry.summary.contains("Imported 2 sprite assets"));
        assert!(entry
            .changed_files
            .iter()
            .any(|file| file.path == ASSET_REGISTRY_FILE
                && file.storage_strategy == ProjectHistoryFileStorageStrategy::StructuredDelta));
        assert!(entry
            .changed_files
            .iter()
            .any(|file| file.path == "assets/sprites/hero.png"
                && file.content_kind == ProjectHistoryFileContentKind::Png
                && file.storage_strategy == ProjectHistoryFileStorageStrategy::SnapshotCopy));
        assert!(entry
            .changed_files
            .iter()
            .any(|file| file.path == "assets/sprites/villain.png"
                && file.content_kind == ProjectHistoryFileContentKind::Png
                && file.storage_strategy == ProjectHistoryFileStorageStrategy::SnapshotCopy));
        assert!(!project_root
            .join(tiles_core::PROJECT_HISTORY_DOCUMENT_FILE_NAME)
            .exists());
        assert!(!history_json.contains(&source_root.display().to_string()));

        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        cleanup_history_document(&history_path);
    }

    #[test]
    fn batch_sprite_import_applies_shared_metadata_defaults() {
        let project_root = temp_workspace_root("sprite-import-batch-defaults-project");
        let source_root = temp_workspace_root("sprite-import-batch-defaults-source");
        let source_path = source_root.join("hero.png");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let result = persist_batch_sprite_asset_import(BatchSpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            imports: vec![BatchSpriteAssetImportItem {
                asset_id: Some("sprite.hero".to_string()),
                name: Some("Hero".to_string()),
                source_path: source_path.display().to_string(),
                target_path: Some("assets/sprites/hero.png".to_string()),
            }],
            defaults: Some(SpriteAssetImportMetadataDefaults {
                provenance: Some(AssetProvenance {
                    author: Some("Example Studio".to_string()),
                    source_url: Some("https://example.invalid/hero".to_string()),
                    created_with_tiles_version: Some(env!("CARGO_PKG_VERSION").to_string()),
                    derived_from_asset_id: None,
                    derived_from_version: None,
                    generated_by: None,
                    generator_version: None,
                    seed: None,
                    generator_recipe_id: None,
                    generator_recipe_path: None,
                    generator_parameters_hash: None,
                }),
                license: Some(AssetLicenseMetadata {
                    id: Some("CC0-1.0".to_string()),
                    name: Some("Creative Commons Zero v1.0 Universal".to_string()),
                    commercial_use_allowed: Some(true),
                    redistribution_allowed: Some(true),
                }),
                license_status: Some(AssetLicenseStatus::Complete),
            }),
        });
        let loaded = load_project(&project_root).expect("project should reload");
        let history_path = result.history_path.as_ref().map(PathBuf::from);

        assert!(result.ok, "{}", result.message);
        assert_eq!(result.imported_count, 1);
        assert_eq!(result.failed_count, 0);
        assert_eq!(result.warning_count, 0);
        assert!(result.results[0].warnings.is_empty());
        let entry = loaded
            .asset_registry
            .assets
            .iter()
            .find(|asset| asset.id == "sprite.hero")
            .expect("imported asset should exist");
        assert_eq!(entry.license_status, AssetLicenseStatus::Complete);
        assert_eq!(
            entry
                .license
                .as_ref()
                .and_then(|license| license.id.as_deref()),
            Some("CC0-1.0")
        );
        assert_eq!(
            entry
                .provenance
                .as_ref()
                .and_then(|provenance| provenance.author.as_deref()),
            Some("Example Studio")
        );
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn batch_sprite_import_generates_unique_ids_against_existing_registry() {
        let project_root = temp_workspace_root("sprite-import-batch-generated-project");
        let source_root = temp_workspace_root("sprite-import-batch-generated-source");
        let source_path = source_root.join("hero.png");
        let mut project = tiles_core::TilesProject::starter("test-project", "Test Project");
        project.asset_registry.assets.push(AssetRegistryEntry::new(
            "sprite.hero",
            "Existing Hero",
            AssetKind::Sprite,
            "assets/sprites/hero.png",
            Vec::new(),
        ));
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&source_path, PNG_2X3_HEADER);

        let result = persist_batch_sprite_asset_import(BatchSpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            imports: vec![BatchSpriteAssetImportItem {
                asset_id: None,
                name: None,
                source_path: source_path.display().to_string(),
                target_path: None,
            }],
            defaults: None,
        });
        let loaded = load_project(&project_root).expect("project should reload");
        let history_path = result.history_path.as_ref().map(PathBuf::from);

        assert!(result.ok, "{}", result.message);
        assert_eq!(result.imported_count, 1);
        assert_eq!(result.results[0].asset_id, "sprite.hero.2");
        assert_eq!(
            result.results[0].copied_path.as_deref(),
            Some("assets/sprites/sprite.hero.2.png")
        );
        assert_eq!(loaded.asset_registry.assets.len(), 2);
        assert!(loaded
            .asset_registry
            .assets
            .iter()
            .any(|asset| asset.id == "sprite.hero.2"));
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn batch_sprite_import_rejects_explicit_duplicate_asset_ids() {
        let project_root = temp_workspace_root("sprite-import-batch-duplicate-project");
        let source_root = temp_workspace_root("sprite-import-batch-duplicate-source");
        let first_source_path = source_root.join("hero.png");
        let second_source_path = source_root.join("villain.png");
        let project = tiles_core::TilesProject::starter("test-project", "Test Project");
        save_project(&project, &project_root).expect("project should save");
        write_fixture(&first_source_path, PNG_2X3_HEADER);
        write_fixture(&second_source_path, PNG_2X3_HEADER);

        let result = persist_batch_sprite_asset_import(BatchSpriteAssetImportRequest {
            project_root: project_root.display().to_string(),
            imports: vec![
                BatchSpriteAssetImportItem {
                    asset_id: Some("sprite.duplicate".to_string()),
                    name: Some("First Duplicate".to_string()),
                    source_path: first_source_path.display().to_string(),
                    target_path: Some("assets/sprites/duplicate-a.png".to_string()),
                },
                BatchSpriteAssetImportItem {
                    asset_id: Some("sprite.duplicate".to_string()),
                    name: Some("Second Duplicate".to_string()),
                    source_path: second_source_path.display().to_string(),
                    target_path: Some("assets/sprites/duplicate-b.png".to_string()),
                },
            ],
            defaults: None,
        });
        let loaded = load_project(&project_root).expect("project should reload");
        let history_path = result.history_path.as_ref().map(PathBuf::from);

        assert!(!result.ok);
        assert_eq!(result.imported_count, 1);
        assert_eq!(result.failed_count, 1);
        assert_eq!(result.results.len(), 2);
        assert!(result.results[0].ok, "{}", result.results[0].message);
        assert_eq!(result.results[0].asset_id, "sprite.duplicate");
        assert!(!result.results[1].ok);
        assert_eq!(result.results[1].asset_id, "sprite.duplicate");
        assert!(result.results[1].message.contains("already exists"));
        assert_eq!(loaded.asset_registry.assets.len(), 1);
        assert_eq!(loaded.asset_registry.assets[0].id, "sprite.duplicate");
        assert!(project_root.join("assets/sprites/duplicate-a.png").exists());
        assert!(!project_root.join("assets/sprites/duplicate-b.png").exists());
        let _ = fs::remove_dir_all(&project_root);
        let _ = fs::remove_dir_all(&source_root);
        if let Some(history_path) = history_path {
            cleanup_history_document(&history_path);
        }
    }

    #[test]
    fn preview_snapshot_for_launch_serializes_for_native_preview() {
        let scene = tiles_core::sample_village_scene();
        let snapshot = preview_snapshot_for_launch(&scene);
        let json = serde_json::to_string(&snapshot).expect("snapshot should serialize");

        snapshot
            .validate()
            .expect("desktop launch snapshot should validate");
        assert_eq!(
            snapshot.source,
            "tiles-engine.desktop.scene:scene.village-preview"
        );
        assert_eq!(snapshot.scene.grid.columns, scene.entities.len() as u32);
        assert_eq!(snapshot.lighting.lights.len(), 2);
        assert!(snapshot
            .lighting
            .lights
            .iter()
            .any(|light| light.id == "light.street-lamp" && light.kind == PreviewLightKind::Point));
        assert!(snapshot
            .lighting
            .lights
            .iter()
            .any(|light| light.id == "light.player-flashlight"
                && light.kind == PreviewLightKind::Cone));
        assert!(snapshot.lighting.probes.iter().any(|probe| {
            probe.id == "probe.light.player-flashlight.beam" && probe.total_level > 0.0
        }));
        assert!(json.contains("sceneBatch"));
        assert!(json.contains("editorOverlayBatch"));
        assert!(json.contains("lighting"));
    }

    #[test]
    fn runtime_lighting_conversion_preserves_metadata_for_preview() {
        let world = sample_playtest_light_query_world();
        let lighting =
            runtime_light_query_world_to_preview_lighting(&world, &default_preview_scene());

        lighting
            .validate()
            .expect("converted runtime lighting should validate");
        let flashlight = lighting
            .lights
            .iter()
            .find(|light| light.id == "light.player-flashlight")
            .expect("flashlight should convert");

        assert_eq!(flashlight.kind, PreviewLightKind::Cone);
        assert_eq!(flashlight.direction_degrees, Some(0.0));
        assert_eq!(flashlight.cone_angle_degrees, Some(35.0));
        assert_eq!(flashlight.falloff, PreviewLightFalloff::Smooth);
        assert!(lighting
            .occluders
            .iter()
            .any(|occluder| occluder.id == "occluder.round-column"));
        assert!(lighting.probes.iter().any(|probe| {
            probe.id == "probe.light.player-flashlight.beam" && probe.direct_level > 0.0
        }));
    }

    #[test]
    fn playtest_domain_report_exercises_dialogue_map_layer_and_particles() {
        let scene = tiles_core::sample_village_scene();
        let report = evaluate_playtest_domain_flow(&scene);
        let outputs = report
            .scenarios
            .iter()
            .flat_map(|scenario| scenario.outputs.iter())
            .cloned()
            .collect::<Vec<_>>();

        assert_eq!(report.scenario_count, 4);
        assert_eq!(report.diagnostic_count, 0);
        assert!(outputs
            .iter()
            .any(|output| output.contains("dialogue.guide.intro")));
        assert!(outputs
            .iter()
            .any(|output| output.contains("map.village -> map.house-interior")));
        assert!(outputs
            .iter()
            .any(|output| output.contains("map.village/decor")));
        assert!(outputs
            .iter()
            .any(|output| output.contains("effect.magic.sparkle")));
        assert!(report
            .runtime_requests
            .dialogue_ids
            .iter()
            .any(|dialogue_id| dialogue_id == "dialogue.guide.intro"));
        assert!(report
            .runtime_requests
            .particle_emitters
            .iter()
            .any(|emitter_id| emitter_id == "effect.magic.sparkle"));
        assert!(report.layer_states.iter().any(|state| {
            state.map_id == "map.village"
                && state.layer_id == "decor"
                && (state.opacity - 0.25).abs() < f32::EPSILON
        }));
        assert!(report.variables.iter().any(|variable| {
            variable.scope == "player"
                && variable.variable_id == "flag.metGuide"
                && variable.value == "true"
        }));
    }

    #[test]
    fn playtest_snapshot_writes_to_unique_temp_root() {
        let snapshot_root = temp_workspace_root("playtest-snapshot-write");
        let _ = fs::remove_dir_all(&snapshot_root);
        let snapshot = preview_snapshot_for_launch(&tiles_core::sample_village_scene());

        let written = write_playtest_snapshot_to(&snapshot_root, &snapshot)
            .expect("playtest snapshot should write");
        let loaded: PreviewSnapshot = serde_json::from_slice(
            &fs::read(&written.snapshot_path).expect("snapshot file should be readable"),
        )
        .expect("snapshot should deserialize");
        let _ = fs::remove_dir_all(&snapshot_root);

        assert_eq!(written.snapshot_root, snapshot_root);
        assert_eq!(
            written
                .snapshot_path
                .file_name()
                .and_then(|name| name.to_str()),
            Some(PLAYTEST_SNAPSHOT_FILE_NAME)
        );
        assert_eq!(loaded.schema_version, snapshot.schema_version);
        assert_eq!(loaded.source, snapshot.source);
    }

    #[test]
    fn playtest_snapshot_cleanup_retains_failed_and_recent_successes() {
        let cache_root = temp_workspace_root("playtest-snapshot-cleanup");
        let _ = fs::remove_dir_all(&cache_root);
        fs::create_dir_all(&cache_root).expect("cache root should be created");

        for index in 0..7 {
            let root = cache_root.join(format!("playtest-{index:02}"));
            fs::create_dir_all(&root).expect("snapshot root should be created");
            fs::write(playtest_launch_marker_path(&root), b"ok")
                .expect("launch marker should be written");
        }

        let failed_root = cache_root.join("playtest-failed");
        fs::create_dir_all(&failed_root).expect("failed snapshot root should be created");
        let current_root = cache_root.join("playtest-06");
        let removed = cleanup_successful_playtest_snapshots(&cache_root, &current_root)
            .expect("cleanup should succeed");

        assert_eq!(removed, 2);
        assert!(failed_root.exists());
        assert!(current_root.exists());
        assert!(!cache_root.join("playtest-00").exists());
        assert!(!cache_root.join("playtest-01").exists());
        assert!(cache_root.join("playtest-02").exists());
        let _ = fs::remove_dir_all(&cache_root);
    }

    #[test]
    fn blocked_playtest_launch_reports_no_snapshot_artifacts() {
        let scene = tiles_core::sample_village_scene();
        let mut snapshot = preview_snapshot_for_launch(&scene);
        snapshot.scene.grid.columns = 0;
        let validation = validate_playtest_snapshot_for_launch(&snapshot);

        assert!(!validation.launch_allowed);

        let launch = blocked_preview_launch(
            Some(&snapshot),
            validation,
            "Native playtest blocked by snapshot validation diagnostics.",
            evaluate_playtest_domain_flow(&scene),
        );

        assert!(!launch.launched);
        assert_eq!(launch.process_id, 0);
        assert!(launch.command.is_empty());
        assert!(launch.snapshot_root.is_empty());
        assert!(launch.snapshot_path.is_empty());
        assert_eq!(launch.snapshot_schema_version, snapshot.schema_version);
        assert!(!launch.snapshot_is_temporary);
        assert_eq!(launch.cleaned_snapshot_count, 0);
        assert!(launch.validation.error_count > 0);
    }

    #[test]
    fn missing_native_preview_binary_returns_clear_error() {
        let scene = tiles_core::sample_village_scene();
        let error = launch_native_preview_from(
            None,
            Path::new("__missing_tiles_workspace__"),
            &scene,
            NativePreviewLaunchStrategy::DevelopmentBinary,
        )
        .expect_err("missing binary should fail");

        assert!(matches!(
            error,
            PreviewLaunchError::BinaryUnavailable { .. }
        ));
        assert!(error
            .to_string()
            .contains("cargo build -p tiles-native-preview"));
    }

    #[test]
    fn packaged_sidecar_launch_without_app_handle_returns_packaging_hint() {
        let scene = tiles_core::sample_village_scene();
        let error = launch_native_preview_from(
            None,
            Path::new("__missing_tiles_workspace__"),
            &scene,
            NativePreviewLaunchStrategy::PackagedSidecar,
        )
        .expect_err("missing app handle should fail before sidecar spawn");

        assert!(matches!(
            error,
            PreviewLaunchError::SidecarUnavailable { .. }
        ));
        assert!(error.to_string().contains("sidecar:prepare"));
        assert!(error.to_string().contains("binaries/tiles-native-preview"));
    }

    fn read_history_document(
        history_path: &Option<String>,
    ) -> (PathBuf, tiles_core::ProjectHistoryDocument) {
        let history_path = PathBuf::from(
            history_path
                .as_deref()
                .expect("history path should be reported"),
        );
        let history: tiles_core::ProjectHistoryDocument = serde_json::from_slice(
            &fs::read(&history_path).expect("history document should be readable"),
        )
        .expect("history document should deserialize");

        history
            .validate()
            .expect("history document should validate");

        (history_path, history)
    }

    fn cleanup_history_document(history_path: &Path) {
        if let Some(parent) = history_path.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }

    fn temp_workspace_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("tiles-engine-{name}-{}", std::process::id()))
    }

    fn transform_pointer_request(
        phase: TransformGizmoPointerPhase,
        selected_entity_id: &str,
        world_position: [f32; 2],
    ) -> TransformGizmoPointerRequest {
        let surface_size = [1152.0, 768.0];
        let pointer_screen = [
            world_position[0] * SCENE_COMPOSER_TILE_SIZE_PX,
            surface_size[1] - world_position[1] * SCENE_COMPOSER_TILE_SIZE_PX,
        ];

        TransformGizmoPointerRequest {
            scene: tiles_core::sample_village_scene(),
            selected_entity_id: Some(selected_entity_id.to_string()),
            state: Some(TransformGizmoUxState::idle(selected_entity_id)),
            drag_session: None,
            phase,
            pointer_screen,
            surface_size,
            snapping: TransformGizmoSnapState::disabled(),
            keyboard_modifiers: TransformGizmoKeyboardModifiers::none(),
        }
    }

    fn write_fixture(path: &Path, bytes: &[u8]) {
        let parent = path.parent().expect("fixture path should have parent");
        fs::create_dir_all(parent).expect("fixture parent should be created");
        fs::write(path, bytes).expect("fixture should be written");
    }
}
