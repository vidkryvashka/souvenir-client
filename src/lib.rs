//! Souvenir — unified client-side native utility and render client for Horizon 26.3 (`7ec3f5b`).
//!
//! Includes:
//! - **ClickGUI** (`panel`): SalHack / Meteor-style draggable, collapsible category plates
//!   (**Render**, **Movement**, **Interaction**, **Client**) with module settings windows,
//!   Safe Mode trigger, and live rebound keybind badges (default **Right Shift**).
//! - **Safe Mode** (`config`): disables and locks all non-render features (Movement & Interaction),
//!   leaving only pure render tweaks (including Freecam) active.
//! - **Persistent Config** (`config`): automatically saved/loaded from `<game_folder>/config/souvenir.toml`.
//! - **Render Modules**:
//!   - **X-Ray** (`xray`): chunk-mesher block filtering with live category toggles (independent of Gamma).
//!   - **Gamma** (`render`): working fullbright & configurable gamma boost on singleplayer and multiplayer.
//!   - **NoFog** (`render`): configurable fog removal per fog type (atmospheric, water, lava, snow).
//!   - **Player ESP** (`render`): 3D wireframe boxes, translucent fills, crosshair tracers, and forced name tags.
//!   - **Elytra Dungeon Finder** (`elytra`): long-range (up to 5,000m) End Ship / Elytra / End City
//!     scanner with far-projected 3D beacons, boxes, tracers, HUD radar, chat alerts, and seed prediction.
//!   - **NewChunks** (`newchunks`): highlights newly generated vs previously visited chunks via flowing
//!     fluid packet updates and initial chunk palette scans.
//! - **Interaction Modules**:
//!   - **Freecam** (`freecam`): detached flying camera with mouse-wheel speed & noclip.
//!   - **AutoFish** (`autofish`): automatic bite detection, reeling, recasting, and rod protection.
//!   - **Bridging** (`bridging`): client-side reach-around block placement (multiplayer & singleplayer).
//!   - **Boat Fly** (`boatfly`): smooth 3D flight while riding boats (WASD, Space up, Ctrl down,
//!     hover/glide, camera yaw lock, multiplayer anti-kick, and no fall damage).

mod autoclicker;
mod autofish;
mod block_esp;
mod boatfly;
mod bridging;
mod chunk_borders;
mod config;
mod elytra;
mod freecam;
mod keybinds;
mod mob_esp;
mod newchunks;
mod panel;
mod render;
mod scaffold;
mod timer;
mod tooltips;
mod waypoints;
mod xray;
mod zoom;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use autoclicker::AutoClickerController;
use autofish::{
    Action as FishAction, AfkController, AfkStrafe, BobberSnapshot, Controller as FishController,
    RodInfo, SoundCue, TickInput as FishTickInput, classify_sound,
};
use block_esp::{BlockEspSettings, BlockEspTarget, BlockEspTracker};
use boatfly::{BoatFlyController, BoatFlyInput};
use bridging::runtime::{Aabb as BridgeAabb, Block as BridgeBlock, World as BridgeWorld};
use chunk_borders::{ChunkBordersSettings, build_border_segments};
use config::{CONFIG_FILE_NAME, LEGACY_CONFIG_FILE_NAME, SuiteConfig};
use elytra::{
    END_DIMENSION_ID, ElytraSettings, ElytraTracker, RenderTarget, SiteKind, cardinal_dir,
    project_within_far, relative_bearing,
};
use keybinds::{
    DEFAULT_KEY_AUTOCLICKER, DEFAULT_KEY_AUTOFISH, DEFAULT_KEY_BLOCK_ESP, DEFAULT_KEY_BOATFLY,
    DEFAULT_KEY_BRIDGING, DEFAULT_KEY_CHUNK_BORDERS, DEFAULT_KEY_ELYTRA, DEFAULT_KEY_ESP,
    DEFAULT_KEY_FREECAM, DEFAULT_KEY_GAMMA, DEFAULT_KEY_MENU, DEFAULT_KEY_MOB_ESP,
    DEFAULT_KEY_NEWCHUNKS, DEFAULT_KEY_NOFOG, DEFAULT_KEY_SAFE_MODE, DEFAULT_KEY_SCAFFOLD,
    DEFAULT_KEY_TIMER, DEFAULT_KEY_WAYPOINT_ADD, DEFAULT_KEY_WAYPOINTS, DEFAULT_KEY_XRAY,
    DEFAULT_KEY_ZOOM, KEY_AUTOCLICKER, KEY_AUTOFISH, KEY_BLOCK_ESP, KEY_BOATFLY, KEY_BRIDGING,
    KEY_CHUNK_BORDERS, KEY_ELYTRA, KEY_ESP, KEY_FREECAM, KEY_GAMMA, KEY_MENU, KEY_MOB_ESP,
    KEY_NEWCHUNKS, KEY_NOFOG, KEY_SAFE_MODE, KEY_SCAFFOLD, KEY_TIMER, KEY_WAYPOINT_ADD,
    KEY_WAYPOINTS, KEY_XRAY, KEY_ZOOM, SuiteKeybinds,
};
use mob_esp::{MobEspSettings, classify_entity_kind};
use mod_api::{
    self, BlockMetadata, BlockPart, BlockRenderVisibilityEvent, CameraPoseEvent, CameraType,
    ClickInput, ClientChatEvent, ClientClickInputEvent, ClientDisconnectingEvent, ClientHost,
    ClientLevelUnloadEvent, ClientTickPostEvent, ComputeFovEvent, ConfigPath, DrawContext,
    EntityOutlineEvent, Flow, FogType, GuiDraw, GuiRenderPostEvent, Hand, Hooks, HostBlockStates,
    HostSide, Identifier, InputKeyEvent, InteractionAttempt, InteractionKey,
    InteractionKeyMappingTriggeredEvent, ItemTooltipEvent, KeyAction, KeyRegistration, LevelRef,
    LoopContext, MouseScrollingEvent, MovementInputEvent, PlaySoundEvent, PlayerRef,
    PlayerTurnEvent, Registrar, RegistrationContext, RenderFogEvent, RenderLevelStage,
    RenderLevelStageEvent, RenderNameTagEvent, RenderPlayerPreEvent, RenderTooltipPreEvent,
    RightClickItemEvent, ScreenCharTypedPreEvent, ScreenClosingEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    ServerboundPlayPacket, Text, TickTargetMillisEvent, WorldDepth, WorldLine, WorldQuad,
};
use mod_api::text::TextStyle;
use tooltips::{
    SHULKER_COLS, SHULKER_ROWS, SHULKER_SLOTS, ShulkerViewSettings, build_better_tooltip_lines,
    compute_shulker_box_origin, extract_shulker_slots, is_shulker_box_id, shulker_accent_rgb,
};
use zoom::ZoomController;
use newchunks::{ChunkAge, ChunkRenderTarget, NewChunksSettings, NewChunksTracker};
use panel::{PanelAction, PanelCanvas, PanelContext, PanelState};
use render::{
    EspSettings, FogKind, GammaCommand, GammaController, NOFOG_END, NOFOG_START, box_center,
    box_edges, box_faces, desired_gamma, extract_legacy_color, extract_nickname_color,
    fallback_player_box, pack_argb, tracer_origin, within_range,
};
use scaffold::{
    ScaffoldController, ScaffoldSettings, encode_set_carried_item, find_placement,
    is_scaffold_block, should_safe_walk,
};
use waypoints::{
    BACKUPS_DIR, COORDS_BACKUP_FILE, ResolvedWaypoint, WAYPOINTS_BACKUP_FILE, WAYPOINTS_FILE,
    Waypoint, WaypointSettings, WaypointStore, WpCommand, build_world_key,
    format_timestamp_compact, parse_chat_command, unix_now_secs,
};
use xray::{Settings as XraySettings, should_hide};

pub use block_esp::{
    BlockEspBatch, ChunkBlockEspScan, TAG_NONE as BLOCK_ESP_TAG_NONE,
    classify_block_name as block_esp_classify_block,
};
pub use boatfly::BoatFlyStep;
pub use elytra::{
    ChunkObservation, ELYTRA_ITEM_ID, ScanBatch, TAG_BREWING_STAND, TAG_CITY_ACCENT,
    TAG_DRAGON_HEAD, TAG_NONE, TAG_PURPUR, classify_block_name as elytra_classify_block,
};
pub use freecam::turn;
pub use keybinds::ALL_DEFAULTS as KEYBIND_DEFAULTS;
pub use newchunks::{NewChunksBatch, is_flowing_fluid_state as newchunks_is_flowing_fluid};
pub use scaffold::is_scaffold_block as scaffold_is_valid_block;
pub use xray::{
    BIT_ENABLED as XRAY_BIT_ENABLED, classify_block_bits as xray_classify_block_bits,
    should_hide_bits as xray_should_hide_bits,
};

const ID: &str = "souvenir";

const MOVES: [&str; 7] = [
    "key.keyboard.w",
    "key.keyboard.s",
    "key.keyboard.a",
    "key.keyboard.d",
    "key.keyboard.space",
    "key.keyboard.left.shift",
    "key.keyboard.left.control",
];
const VIEWS: [CameraType; 3] = [
    CameraType::FirstPerson,
    CameraType::ThirdPersonBack,
    CameraType::ThirdPersonFront,
];

const FISHING_ROD_ID: &str = "minecraft:fishing_rod";
const FISHING_BOBBER_ID: &str = "minecraft:fishing_bobber";
const PLAYER_KIND_ID: &str = "minecraft:player";
const BOBBER_SCAN_RADIUS: f64 = 36.0;
const MAX_QUEUED_SOUNDS: usize = 32;

const KEYBIND_SYNC_INTERVAL_TICKS: u8 = 10;
const ELYTRA_SCAN_INTERVAL_TICKS: u8 = 5;
const NEWCHUNKS_SCAN_INTERVAL_TICKS: u8 = 5;
const BLOCK_ESP_SCAN_INTERVAL_TICKS: u8 = 5;
const BLOCK_ESP_MAX_RENDER_TARGETS: usize = 256;
const BLOCK_ESP_MAX_TRACERS: usize = 24;
const ELYTRA_BEACON_TOP_Y: f64 = 256.0;
const ELYTRA_HUD_MAX_ROWS: usize = 5;
const ELYTRA_WORLD_MAX_PREDICTED: usize = 12;

struct SharedState {
    config_loaded: bool,
    cfg: SuiteConfig,
    applied_xray: XraySettings,
    in_world: bool,
    gamma_ctrl: GammaController,
    seen_players: HashSet<u32>,
    fish: FishController,
    fish_afk: AfkController,
    autoclicker_ctrl: AutoClickerController,
    zoom_ctrl: ZoomController,
    sounds: Vec<SoundCue>,
    panel: PanelState,
    keybinds: SuiteKeybinds,
    keybind_sync_cooldown: u8,
    close_panel_requested: bool,
    toggle_freecam_requested: bool,
    elytra_tracker: ElytraTracker,
    elytra_scan_cooldown: u8,
    newchunks_tracker: NewChunksTracker,
    newchunks_scan_cooldown: u8,
    block_esp_tracker: BlockEspTracker,
    block_esp_scan_cooldown: u8,
    boatfly_ctrl: BoatFlyController,
    boatfly_input: BoatFlyInput,
    scaffold_ctrl: ScaffoldController,
    scaffold_jumping: bool,
    waypoints_loaded: bool,
    waypoints: WaypointStore,
    player_was_alive: bool,
    last_alive_pos: Option<[i32; 3]>,
    player_nick_colors_by_id: HashMap<u32, u32>,
    player_nick_colors_by_name: HashMap<String, u32>,
    nick_color_sync_cooldown: u8,
}

impl Default for SharedState {
    fn default() -> Self {
        let cfg = SuiteConfig::default();
        Self {
            config_loaded: false,
            applied_xray: cfg.xray,
            cfg,
            in_world: false,
            gamma_ctrl: GammaController::default(),
            seen_players: HashSet::new(),
            fish: FishController::default(),
            fish_afk: AfkController::default(),
            autoclicker_ctrl: AutoClickerController::default(),
            zoom_ctrl: ZoomController::default(),
            sounds: Vec::new(),
            panel: PanelState::default(),
            keybinds: SuiteKeybinds::default(),
            keybind_sync_cooldown: 0,
            close_panel_requested: false,
            toggle_freecam_requested: false,
            elytra_tracker: ElytraTracker::default(),
            elytra_scan_cooldown: 0,
            newchunks_tracker: NewChunksTracker::default(),
            newchunks_scan_cooldown: 0,
            block_esp_tracker: BlockEspTracker::default(),
            block_esp_scan_cooldown: 0,
            boatfly_ctrl: BoatFlyController::default(),
            boatfly_input: BoatFlyInput::default(),
            scaffold_ctrl: ScaffoldController::default(),
            scaffold_jumping: false,
            waypoints_loaded: false,
            waypoints: WaypointStore::default(),
            player_was_alive: false,
            last_alive_pos: None,
            player_nick_colors_by_id: HashMap::new(),
            player_nick_colors_by_name: HashMap::new(),
            nick_color_sync_cooldown: 0,
        }
    }
}

static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();
static BRIDGING_ENABLED: AtomicBool = AtomicBool::new(false);
static ELYTRA_SCAN_DUE: AtomicBool = AtomicBool::new(false);
static KEYBIND_SYNC_DUE: AtomicBool = AtomicBool::new(true);
static NEWCHUNKS_ACTIVE: AtomicBool = AtomicBool::new(false);
static NEWCHUNKS_SCAN_DUE: AtomicBool = AtomicBool::new(false);
static BLOCK_ESP_SCAN_DUE: AtomicBool = AtomicBool::new(false);
static CAMERA_FAR_BITS: AtomicU32 = AtomicU32::new(512.0_f32.to_bits());
static AUTO_SEED_PROBED: AtomicBool = AtomicBool::new(false);
static XRAY_BITS: AtomicU16 = AtomicU16::new(0);
static SCAFFOLD_ACTIVE: AtomicBool = AtomicBool::new(false);
static SCAFFOLD_HOTBAR_SLOT: AtomicU8 = AtomicU8::new(u8::MAX);
static SHARP_OUTLINE_ACTIVE: AtomicBool = AtomicBool::new(false);
static SHARP_OUTLINE_RADIUS_PX: AtomicU32 = AtomicU32::new(1);
static SHARP_OUTLINE_BYTES: OnceLock<Mutex<Vec<u8>>> = OnceLock::new();

fn state() -> &'static Mutex<SharedState> {
    STATE.get_or_init(|| Mutex::new(SharedState::default()))
}

fn config_path() -> ConfigPath {
    ConfigPath::new(CONFIG_FILE_NAME).expect("static config path is valid")
}

fn legacy_config_path() -> ConfigPath {
    ConfigPath::new(LEGACY_CONFIG_FILE_NAME).expect("static legacy config path is valid")
}

fn load_config_from_disk(host: &dyn ClientHost) -> Option<SuiteConfig> {
    let path = config_path();
    match host.config_files().read(&path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            Some(SuiteConfig::from_toml(&text))
        }
        Err(_) => None,
    }
}

fn load_legacy_config_from_disk(host: &dyn ClientHost) -> Option<SuiteConfig> {
    let path = legacy_config_path();
    match host.config_files().read(&path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            Some(SuiteConfig::from_toml(&text))
        }
        Err(_) => None,
    }
}

fn save_config_to_disk(host: &dyn ClientHost, cfg: &SuiteConfig) {
    let path = config_path();
    let content = cfg.to_toml();
    if let Err(err) = host.config_files().write(&path, content.as_bytes()) {
        eprintln!("[{ID}] failed to save config/{CONFIG_FILE_NAME}: {err:?}");
    }
}

fn sharp_outline_radius_from_width(line_width: f32) -> u32 {
    if !line_width.is_finite() || line_width <= 1.5 {
        1
    } else if line_width <= 3.0 {
        2
    } else if line_width <= 4.5 {
        3
    } else {
        4
    }
}

fn sync_atomics(cfg: &SuiteConfig) {
    let safe = cfg.safe_mode;
    BRIDGING_ENABLED.store(!safe && cfg.bridging_enabled, Ordering::Relaxed);
    NEWCHUNKS_ACTIVE.store(cfg.newchunks.enabled, Ordering::Relaxed);
    XRAY_BITS.store(cfg.xray.to_bits(), Ordering::Relaxed);
    SCAFFOLD_ACTIVE.store(!safe && cfg.scaffold.enabled, Ordering::Relaxed);

    let player_outline = cfg.esp.enabled && cfg.esp.show_outline;
    let mob_outline = cfg.mob_esp.enabled && cfg.mob_esp.show_outline;
    SHARP_OUTLINE_ACTIVE.store(player_outline || mob_outline, Ordering::Relaxed);
    let active_width = match (player_outline, mob_outline) {
        (true, true) => cfg.esp.line_width.min(cfg.mob_esp.line_width),
        (true, false) => cfg.esp.line_width,
        (false, true) => cfg.mob_esp.line_width,
        (false, false) => 1.0,
    };
    SHARP_OUTLINE_RADIUS_PX.store(
        sharp_outline_radius_from_width(active_width),
        Ordering::Relaxed,
    );
}

fn enforce_safe_mode_runtime(guard: &mut SharedState) {
    guard.cfg.enforce_safe_mode();
    if guard.cfg.safe_mode {
        guard.boatfly_ctrl.reset();
        guard.boatfly_input = BoatFlyInput::default();
        guard.scaffold_ctrl.reset();
        guard.scaffold_jumping = false;
        guard.fish.reset();
        let interval = guard.cfg.autofish.afk_interval_secs;
        guard.fish_afk.reset(interval);
        guard.autoclicker_ctrl.reset();
        guard.sounds.clear();
    }
    sync_atomics(&guard.cfg);
}

fn ensure_config_loaded(host: &dyn ClientHost, guard: &mut SharedState) {
    if !guard.config_loaded {
        guard.config_loaded = true;
        if let Some(loaded) = load_config_from_disk(host) {
            guard.cfg = loaded;
        } else if let Some(migrated) = load_legacy_config_from_disk(host) {
            guard.cfg = migrated;
            save_config_to_disk(host, &guard.cfg);
        } else {
            save_config_to_disk(host, &guard.cfg);
        }
        enforce_safe_mode_runtime(guard);
    }
    if !guard.waypoints_loaded {
        guard.waypoints_loaded = true;
        if let Some(loaded) = load_waypoints_from_disk(host) {
            guard.waypoints.replace_all(loaded);
        } else {
            save_waypoints_and_coords(host, &guard.waypoints, true);
        }
    }
}

fn waypoints_path() -> ConfigPath {
    ConfigPath::new(WAYPOINTS_FILE).expect("static waypoints path is valid")
}

fn waypoints_backup_path() -> ConfigPath {
    ConfigPath::new(WAYPOINTS_BACKUP_FILE).expect("static waypoints backup path is valid")
}

fn coords_backup_path() -> ConfigPath {
    ConfigPath::new(COORDS_BACKUP_FILE).expect("static coords backup path is valid")
}

fn load_waypoints_from_disk(host: &dyn ClientHost) -> Option<Vec<Waypoint>> {
    let files = host.config_files();
    if let Ok(bytes) = files.read(&waypoints_path()) {
        let text = String::from_utf8_lossy(&bytes);
        return Some(WaypointStore::from_toml(&text));
    }
    if let Ok(bytes) = files.read(&waypoints_backup_path()) {
        let text = String::from_utf8_lossy(&bytes);
        return Some(WaypointStore::from_toml(&text));
    }
    None
}

fn save_waypoints_and_coords(
    host: &dyn ClientHost,
    store: &WaypointStore,
    update_rolling_backup: bool,
) {
    let files = host.config_files();
    let toml = store.to_toml();
    if let Err(err) = files.write(&waypoints_path(), toml.as_bytes()) {
        eprintln!("[{ID}] failed to save config/{WAYPOINTS_FILE}: {err:?}");
    }
    if update_rolling_backup
        && let Err(err) = files.write(&waypoints_backup_path(), toml.as_bytes())
    {
        eprintln!("[{ID}] failed to save config/{WAYPOINTS_BACKUP_FILE}: {err:?}");
    }
    let txt = store.to_coords_backup_txt(unix_now_secs());
    if let Err(err) = files.write(&coords_backup_path(), txt.as_bytes()) {
        eprintln!("[{ID}] failed to save config/{COORDS_BACKUP_FILE}: {err:?}");
    }
}

fn backup_waypoints_snapshot(
    host: &dyn ClientHost,
    store: &WaypointStore,
) -> Result<(String, String), String> {
    let now = unix_now_secs();
    let ts = format_timestamp_compact(now);
    let files = host.config_files();
    let toml = store.to_toml();
    let txt = store.to_coords_backup_txt(now);

    let _ = files.write(&waypoints_backup_path(), toml.as_bytes());
    let _ = files.write(&coords_backup_path(), txt.as_bytes());

    let snap_toml_rel = format!("{BACKUPS_DIR}/waypoints-{ts}.toml");
    let snap_txt_rel = format!("{BACKUPS_DIR}/coords-{ts}.txt");
    let snap_toml_path = ConfigPath::new(&snap_toml_rel).map_err(|e| format!("{e:?}"))?;
    let snap_txt_path = ConfigPath::new(&snap_txt_rel).map_err(|e| format!("{e:?}"))?;
    files
        .write(&snap_toml_path, toml.as_bytes())
        .map_err(|e| format!("{e:?}"))?;
    files
        .write(&snap_txt_path, txt.as_bytes())
        .map_err(|e| format!("{e:?}"))?;
    Ok((snap_toml_rel, snap_txt_rel))
}

fn restore_waypoints_from_backup(
    host: &dyn ClientHost,
    store: &mut WaypointStore,
) -> Result<usize, String> {
    let bytes = host
        .config_files()
        .read(&waypoints_backup_path())
        .map_err(|e| format!("Backup file not readable ({e:?})"))?;
    let text = String::from_utf8_lossy(&bytes);
    let parsed = WaypointStore::from_toml(&text);
    let added = store.restore_merge(parsed);
    if added > 0 {
        save_waypoints_and_coords(host, store, false);
    }
    Ok(added)
}

fn sync_waypoint_world(host: &dyn ClientHost, guard: &mut SharedState) {
    if let Some(srv) = host.client_session().client_server() {
        let key = build_world_key(
            srv.save_folder.as_deref(),
            srv.address.as_deref(),
            srv.name.as_deref(),
            srv.integrated_local,
        );
        guard.waypoints.set_world(key);
    }
}

fn current_player_block_pos(host: &dyn ClientHost) -> Option<[i32; 3]> {
    let pos = host
        .local_player()
        .and_then(|p| p.entity().position(host))
        .or_else(|| host.camera().map(|c| c.position))?;
    Some([
        pos[0].floor() as i32,
        pos[1].floor() as i32,
        pos[2].floor() as i32,
    ])
}

fn current_player_pos(host: &dyn ClientHost) -> Option<[f64; 3]> {
    host.local_player()
        .and_then(|p| p.entity().position(host))
        .or_else(|| host.camera().map(|c| c.position))
}

fn apply_panel_action(host: &dyn ClientHost, action: PanelAction, guard: &mut SharedState) {
    if action.reset_defaults {
        guard.cfg = SuiteConfig::default();
        enforce_safe_mode_runtime(guard);
        save_config_to_disk(host, &guard.cfg);
    } else if action.reload_now {
        if let Some(loaded) = load_config_from_disk(host) {
            guard.cfg = loaded;
            enforce_safe_mode_runtime(guard);
        }
    } else if action.config_changed || action.save_now {
        enforce_safe_mode_runtime(guard);
        save_config_to_disk(host, &guard.cfg);
    }

    if action.clear_elytra_cache {
        guard.elytra_tracker.clear_found();
        guard.elytra_scan_cooldown = 0;
        if guard.cfg.elytra.enabled {
            ELYTRA_SCAN_DUE.store(true, Ordering::Release);
        }
    } else if (action.config_changed || action.reload_now) && guard.cfg.elytra.enabled {
        guard.elytra_scan_cooldown = 0;
        ELYTRA_SCAN_DUE.store(true, Ordering::Release);
    }

    if action.clear_newchunks_cache {
        guard.newchunks_tracker.clear();
        guard.newchunks_scan_cooldown = 0;
        if guard.cfg.newchunks.enabled {
            NEWCHUNKS_SCAN_DUE.store(true, Ordering::Release);
        }
    } else if (action.config_changed || action.reload_now) && guard.cfg.newchunks.enabled {
        guard.newchunks_scan_cooldown = 0;
        NEWCHUNKS_SCAN_DUE.store(true, Ordering::Release);
    }

    if action.clear_block_esp_cache {
        guard.block_esp_tracker.clear();
        guard.block_esp_scan_cooldown = 0;
        if guard.cfg.block_esp.enabled {
            BLOCK_ESP_SCAN_DUE.store(true, Ordering::Release);
        }
    } else if (action.config_changed || action.reload_now) && guard.cfg.block_esp.enabled {
        guard.block_esp_scan_cooldown = 0;
        BLOCK_ESP_SCAN_DUE.store(true, Ordering::Release);
    }

    if action.add_waypoint_here {
        sync_waypoint_world(host, guard);
        let draft = guard.panel.take_waypoint_name_draft();
        if let Some(pos) = current_player_block_pos(host) {
            let name_opt = if draft.trim().is_empty() {
                None
            } else {
                Some(draft.as_str())
            };
            let color = guard.cfg.waypoints.default_color;
            let _ = guard.waypoints.add(name_opt, pos, color, unix_now_secs());
            save_waypoints_and_coords(host, &guard.waypoints, true);
            guard.panel.set_status("Waypoint saved & backed up!");
        } else {
            guard.panel.set_status("Join a world to add waypoints");
        }
    }

    if action.backup_waypoints_now {
        match backup_waypoints_snapshot(host, &guard.waypoints) {
            Ok(_) => guard.panel.set_status("Coords backup snapshot saved!"),
            Err(_) => guard.panel.set_status("Backup write failed"),
        }
    }

    if action.restore_waypoints_backup {
        match restore_waypoints_from_backup(host, &mut guard.waypoints) {
            Ok(0) => guard.panel.set_status("Backup already up to date"),
            Ok(_) => guard.panel.set_status("Restored missing waypoints!"),
            Err(_) => guard.panel.set_status("No backup file found"),
        }
    }

    if let Some(id) = action.toggle_waypoint_id
        && guard.waypoints.toggle_visible(id).is_some()
    {
        save_waypoints_and_coords(host, &guard.waypoints, false);
        guard.panel.set_status("Updated waypoint visibility");
    }

    if let Some(id) = action.delete_waypoint_id {
        let toml = guard.waypoints.to_toml();
        let _ = host
            .config_files()
            .write(&waypoints_backup_path(), toml.as_bytes());
        if guard.waypoints.remove(id).is_some() {
            save_waypoints_and_coords(host, &guard.waypoints, false);
            guard
                .panel
                .set_status("Deleted (recoverable via Restore)");
        }
    }

    if action.close_panel {
        guard.close_panel_requested = true;
    }
    if action.toggle_freecam {
        guard.toggle_freecam_requested = true;
    }
}

/// Mixin entrypoint: updates the active dimension ID whenever the player switches dimensions.
pub fn set_current_dimension(dim_id: &str) {
    if let Ok(mut guard) = state().lock() {
        guard.waypoints.set_dimension(dim_id);
    }
}

/// Mixin entrypoint: caches the current camera far clip plane (`depth_far`) for distant ESP projection.
pub fn set_camera_far(far: f32) {
    if far.is_finite() && far > 64.0 {
        CAMERA_FAR_BITS.store(far.to_bits(), Ordering::Relaxed);
    }
}

/// Mixin entrypoint called from `src/mixins/fullbright.rs` right after `Game::hold_fullbright`.
pub fn take_gamma_command(settings_gamma: f32, renderer_gamma: Option<f32>) -> GammaCommand {
    let Ok(mut guard) = state().lock() else {
        return GammaCommand::default();
    };
    let target = desired_gamma(guard.in_world, guard.cfg.gamma);
    guard
        .gamma_ctrl
        .next_command(target, settings_gamma, renderer_gamma)
}

/// Mixin entrypoint: atomically consumes a scheduled live keybind sync request.
pub fn take_keybind_sync_request() -> bool {
    KEYBIND_SYNC_DUE.swap(false, Ordering::AcqRel)
}

/// Mixin entrypoint: updates live user-bound keybinds read from Horizon's `settings.mods`.
pub fn submit_keybinds(updates: Vec<(&str, String, u32)>) {
    if let Ok(mut guard) = state().lock() {
        for (id, key, modifiers) in updates {
            guard.keybinds.set(id, key, modifiers);
        }
    }
}

/// Mixin entrypoint: atomically consumes a scheduled Elytra Finder scan request.
pub fn take_elytra_scan_request() -> bool {
    ELYTRA_SCAN_DUE.swap(false, Ordering::AcqRel)
}

/// Mixin entrypoint: whether loaded chunks & item frames should be scanned in `dim_id`.
pub fn elytra_should_scan_dim(dim_id: &str) -> bool {
    let Ok(guard) = state().lock() else {
        return false;
    };
    guard.in_world
        && guard.cfg.elytra.enabled
        && (!guard.cfg.elytra.end_only || dim_id == END_DIMENSION_ID)
}

/// Mixin entrypoint: returns a snapshot of already-scanned chunk stamps to skip unchanged chunks.
pub fn elytra_chunk_stamps() -> HashMap<(i32, i32), usize> {
    state()
        .lock()
        .map(|g| g.elytra_tracker.chunk_stamps())
        .unwrap_or_default()
}

/// Mixin entrypoint: atomically claims a one-shot singleplayer world-seed probe per world session.
pub fn take_auto_seed_probe() -> bool {
    let in_world = state().lock().map(|g| g.in_world).unwrap_or(false);
    if !in_world {
        return false;
    }
    !AUTO_SEED_PROBED.swap(true, Ordering::AcqRel)
}

/// Mixin entrypoint: stores the singleplayer world seed queried from the integrated server.
pub fn set_elytra_auto_seed(seed: i64) {
    if let Ok(mut guard) = state().lock() {
        guard.elytra_tracker.set_auto_seed(seed);
    }
}

/// Mixin entrypoint: submits chunk & item-frame scan results to the Elytra Finder tracker.
pub fn submit_elytra_scan(batch: ScanBatch) {
    if let Ok(mut guard) = state().lock() {
        let settings = guard.cfg.elytra;
        guard.elytra_tracker.apply_scan(batch, settings);
    }
}

/// Mixin entrypoint: fast atomic check for whether NewChunks should inspect `server_block` updates.
pub fn newchunks_active() -> bool {
    NEWCHUNKS_ACTIVE.load(Ordering::Relaxed)
}

/// Mixin entrypoint: records a live server flowing-fluid block update in chunk `(cx, cz)`.
pub fn notify_newchunks_fluid_update(cx: i32, cz: i32) {
    if let Ok(mut guard) = state().lock()
        && guard.in_world
        && guard.cfg.newchunks.enabled
    {
        guard.newchunks_tracker.record_fluid_update(cx, cz);
    }
}

/// Mixin entrypoint: atomically consumes a scheduled initial-chunk NewChunks palette scan request.
pub fn take_newchunks_scan_request() -> bool {
    NEWCHUNKS_SCAN_DUE.swap(false, Ordering::AcqRel)
}

/// Mixin entrypoint: returns a snapshot of chunks already classified by NewChunks.
pub fn newchunks_seen_snapshot() -> HashSet<(i32, i32)> {
    state()
        .lock()
        .map(|g| g.newchunks_tracker.seen_snapshot())
        .unwrap_or_default()
}

/// Mixin entrypoint: submits newly seen chunk flowing-fluid initial scans to the NewChunks tracker.
pub fn submit_newchunks_scan(batch: NewChunksBatch) {
    if let Ok(mut guard) = state().lock() {
        guard.newchunks_tracker.apply_batch(batch);
    }
}

/// Mixin entrypoint: atomically consumes a scheduled Block ESP chunk scan request.
pub fn take_block_esp_scan_request() -> bool {
    BLOCK_ESP_SCAN_DUE.swap(false, Ordering::AcqRel)
}

/// Mixin entrypoint: returns a snapshot of already-scanned chunk stamps for Block ESP.
pub fn block_esp_chunk_stamps() -> HashMap<(i32, i32), usize> {
    state()
        .lock()
        .map(|g| g.block_esp_tracker.chunk_stamps())
        .unwrap_or_default()
}

/// Mixin entrypoint: submits chunk Block ESP scan results.
pub fn submit_block_esp_scan(batch: BlockEspBatch) {
    if let Ok(mut guard) = state().lock() {
        guard.block_esp_tracker.apply_batch(batch);
    }
}

/// Mixin entrypoint: fast lock-free check for whether X-Ray is currently active (suppresses LOD).
pub fn xray_active() -> bool {
    (XRAY_BITS.load(Ordering::Relaxed) & XRAY_BIT_ENABLED) != 0
}

/// Mixin entrypoint: lock-free packed X-Ray settings bitmask for O(1) visibility filtering.
pub fn xray_settings_bits() -> u16 {
    XRAY_BITS.load(Ordering::Relaxed)
}

/// Mixin entrypoint: fast atomic check for whether Souvenir's crisp thin ESP outline is active.
pub fn sharp_outline_active() -> bool {
    SHARP_OUTLINE_ACTIVE.load(Ordering::Relaxed)
}

/// Mixin entrypoint: configured crisp outline thickness in pixels (`1..=4`, default `1`).
pub fn sharp_outline_radius_px() -> u32 {
    SHARP_OUTLINE_RADIUS_PX.load(Ordering::Relaxed).clamp(1, 4)
}

/// Mixin entrypoint: clears the per-frame silhouette vertex buffer before `Game::entity_geometry`.
pub fn clear_sharp_outline_vertices() {
    if let Some(buf) = SHARP_OUTLINE_BYTES.get()
        && let Ok(mut guard) = buf.lock()
    {
        guard.clear();
    }
}

/// Mixin entrypoint: appends one glowing entity's quads (`pos`, `uv`) in pure configured `rgb`.
pub fn push_sharp_outline_quads<I>(vertices: I, rgb: u32)
where
    I: IntoIterator<Item = ([f32; 3], [f32; 2])>,
{
    let rgba = [
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
        255u8,
    ];
    let buf = SHARP_OUTLINE_BYTES.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut guard) = buf.lock() {
        for (pos, uv) in vertices {
            guard.extend_from_slice(&pos[0].to_ne_bytes());
            guard.extend_from_slice(&pos[1].to_ne_bytes());
            guard.extend_from_slice(&pos[2].to_ne_bytes());
            guard.extend_from_slice(&uv[0].to_ne_bytes());
            guard.extend_from_slice(&uv[1].to_ne_bytes());
            guard.extend_from_slice(&rgba);
        }
    }
}

/// Mixin entrypoint: drains the frame's packed silhouette vertex bytes (`24` bytes/vertex) and quad count.
pub fn take_sharp_outline_bytes() -> (Vec<u8>, u32) {
    let Some(buf) = SHARP_OUTLINE_BYTES.get() else {
        return (Vec::new(), 0);
    };
    let Ok(mut guard) = buf.lock() else {
        return (Vec::new(), 0);
    };
    if guard.len() < 96 {
        guard.clear();
        return (Vec::new(), 0);
    }
    // Truncate to whole quads (4 vertices * 24 bytes = 96 bytes per quad).
    let quads = (guard.len() / 96) as u32;
    let valid_len = quads as usize * 96;
    guard.truncate(valid_len);
    (std::mem::take(&mut *guard), quads)
}

/// Mixin entrypoint: fast atomic check for whether Scaffold is currently active.
pub fn scaffold_active() -> bool {
    SCAFFOLD_ACTIVE.load(Ordering::Relaxed)
}

/// Mixin entrypoint: caches the first hotbar slot (`0..=8`) holding a valid scaffold block.
pub fn set_scaffold_hotbar_slot(slot: Option<u8>) {
    SCAFFOLD_HOTBAR_SLOT.store(slot.filter(|&s| s < 9).unwrap_or(u8::MAX), Ordering::Relaxed);
}

/// Mixin entrypoint called from `src/mixins/boatfly.rs` right before `Boat::take_movement`.
pub fn step_boat_fly(camera_yaw: f32, boat_yaw: f32, on_ground: bool) -> Option<BoatFlyStep> {
    let Ok(mut guard) = state().lock() else {
        return None;
    };
    if !guard.in_world || guard.cfg.safe_mode {
        return None;
    }
    let settings = guard.cfg.boatfly;
    let input = guard.boatfly_input;
    guard
        .boatfly_ctrl
        .step(settings, input, camera_yaw, boat_yaw, on_ground)
}

const GUI_MONO_FONT_ID: &str = "souvenir:mono";

fn styled_mono_text(s: &str, hex_color: Option<&str>) -> Text {
    let mut style = TextStyle::default();
    style.font = Some(GUI_MONO_FONT_ID.to_owned());
    if let Some(hex) = hex_color {
        style.color = Some(hex.to_owned());
    }
    Text::literal(s).with_style(style)
}

fn draw_gui_text(
    draw: &mut dyn DrawContext,
    use_mono: bool,
    text: &str,
    at: [f32; 2],
    argb: u32,
    shadow: bool,
) {
    if use_mono {
        let cmd = GuiDraw::Text {
            text: styled_mono_text(text, None),
            x: at[0].round() as i32,
            y: at[1].round() as i32,
            color: argb,
            shadow,
        };
        if draw.gui_paint(&[cmd]).is_ok() {
            return;
        }
    }
    draw.text(text, at, argb, shadow);
}

fn measure_gui_text(host: &dyn ClientHost, draw: &dyn DrawContext, use_mono: bool, text: &str) -> f32 {
    if use_mono
        && let Ok(w) = host.text_width(&styled_mono_text(text, None))
        && w > 0
    {
        return w as f32;
    }
    draw.text_width(text)
}

struct DrawContextCanvas<'a> {
    host: &'a dyn ClientHost,
    draw: &'a mut dyn DrawContext,
    use_mono: bool,
}

impl PanelCanvas for DrawContextCanvas<'_> {
    fn size(&self) -> [f32; 2] {
        self.draw.size()
    }

    fn fill(&mut self, rect: [f32; 4], argb: u32) {
        self.draw.fill(rect, argb);
    }

    fn fill_gradient(&mut self, rect: [f32; 4], top_argb: u32, bottom_argb: u32) {
        self.draw.fill_gradient(rect, top_argb, bottom_argb);
    }

    fn text(&mut self, text: &str, at: [f32; 2], argb: u32, shadow: bool) {
        draw_gui_text(self.draw, self.use_mono, text, at, argb, shadow);
    }

    fn text_width(&self, text: &str) -> f32 {
        measure_gui_text(self.host, self.draw, self.use_mono, text)
    }

    fn push_clip(&mut self, rect: [f32; 4]) {
        let _ = self.draw.push_clip(rect);
    }

    fn pop_clip(&mut self) {
        let _ = self.draw.pop_clip();
    }
}

#[derive(Clone, Copy, Default)]
struct XrayPart;

#[mod_api::horizon_part]
impl BlockPart for XrayPart {
    fn block_render_visibility(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        let settings = state()
            .lock()
            .map(|g| g.cfg.xray)
            .unwrap_or_default();
        if !settings.enabled {
            event.hidden = false;
            return;
        }
        let block_id = event.state.block().id(host);
        event.hidden = should_hide(&block_id, settings);
    }
}

#[derive(Default)]
struct Mod;

fn notify(host: &mut dyn ClientHost, enabled: bool, message: &str) {
    if enabled {
        let _ = host.chat_line(Text::literal(message));
    }
}

fn enter_freecam(host: &mut dyn ClientHost, settings: freecam::Settings) {
    let Some(camera) = host.camera() else { return };
    let view = VIEWS
        .iter()
        .position(|v| *v == host.camera_type())
        .unwrap_or(0) as u8;
    freecam::set_settings(settings);
    freecam::start(camera.position, camera.yaw, camera.pitch, view);
    host.set_camera_type(CameraType::ThirdPersonBack);
}

fn exit_freecam(host: &mut dyn ClientHost) {
    if let Some(view) = freecam::stop() {
        host.set_camera_type(VIEWS[usize::from(view).min(VIEWS.len() - 1)]);
    }
}

fn held_fishing_rod(host: &dyn ClientHost, player: PlayerRef) -> Option<RodInfo> {
    let living = host.living(player.entity())?;
    for hand in [Hand::Main, Hand::Off] {
        let Some(stack) = living.hand_item(host, hand) else {
            continue;
        };
        let item_key = stack.item();
        if item_key.id(host) == FISHING_ROD_ID {
            let remaining = host
                .max_damage(item_key)
                .filter(|&max| max > 0)
                .map(|max| max.saturating_sub(stack.damage()));
            return Some(RodInfo {
                remaining_durability: remaining,
            });
        }
    }
    None
}

fn is_bobber_entity(host: &dyn ClientHost, entity: mod_api::EntityRef) -> bool {
    if entity
        .kind(host)
        .is_some_and(|kind| kind.id(host) == FISHING_BOBBER_ID)
    {
        return true;
    }
    entity.name(host).is_some_and(|name| {
        name.eq_ignore_ascii_case("fishing bobber") || name == FISHING_BOBBER_ID
    })
}

fn scan_bobbers(host: &dyn ClientHost, player: PlayerRef, center: [f64; 3]) -> Vec<BobberSnapshot> {
    let Some(level) = player.level(host) else {
        return Vec::new();
    };
    let min = [
        center[0] - BOBBER_SCAN_RADIUS,
        center[1] - BOBBER_SCAN_RADIUS,
        center[2] - BOBBER_SCAN_RADIUS,
    ];
    let max = [
        center[0] + BOBBER_SCAN_RADIUS,
        center[1] + BOBBER_SCAN_RADIUS,
        center[2] + BOBBER_SCAN_RADIUS,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return Vec::new();
    };
    let mut bobbers = Vec::new();
    for entity in entities {
        if !is_bobber_entity(host, entity) {
            continue;
        }
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let vel = entity.velocity(host).unwrap_or([0.0; 3]);
        bobbers.push(BobberSnapshot {
            id: entity.id(),
            pos,
            vel,
        });
    }
    bobbers
}

fn reset_world_state() {
    let _ = freecam::stop();
    ELYTRA_SCAN_DUE.store(false, Ordering::Relaxed);
    NEWCHUNKS_SCAN_DUE.store(false, Ordering::Relaxed);
    BLOCK_ESP_SCAN_DUE.store(false, Ordering::Relaxed);
    AUTO_SEED_PROBED.store(false, Ordering::Relaxed);
    SCAFFOLD_HOTBAR_SLOT.store(u8::MAX, Ordering::Relaxed);
    if let Ok(mut guard) = state().lock() {
        guard.in_world = false;
        clear_sharp_outline_vertices();
        guard.seen_players.clear();
        guard.fish.reset();
        let afk_interval = guard.cfg.autofish.afk_interval_secs;
        guard.fish_afk.reset(afk_interval);
        guard.autoclicker_ctrl.reset();
        guard.zoom_ctrl.reset();
        guard.sounds.clear();
        guard.close_panel_requested = false;
        guard.toggle_freecam_requested = false;
        guard.panel.on_close();
        guard.elytra_tracker.reset();
        guard.elytra_scan_cooldown = 0;
        guard.newchunks_tracker.reset();
        guard.newchunks_scan_cooldown = 0;
        guard.block_esp_tracker.reset();
        guard.block_esp_scan_cooldown = 0;
        guard.boatfly_ctrl.reset();
        guard.boatfly_input = BoatFlyInput::default();
        guard.scaffold_ctrl.reset();
        guard.scaffold_jumping = false;
        guard.player_was_alive = false;
        guard.last_alive_pos = None;
        guard.player_nick_colors_by_id.clear();
        guard.player_nick_colors_by_name.clear();
        guard.nick_color_sync_cooldown = 0;
    }
}

struct ClientBlockWorld<'a> {
    host: &'a dyn ClientHost,
    level: LevelRef,
}

impl BridgeWorld for ClientBlockWorld<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<BridgeBlock> {
        if !self.level.is_loaded(self.host, pos)
            || self.level.in_world_bounds(self.host, pos) != Some(true)
        {
            return None;
        }
        let state = self.level.block_state(self.host, pos)?;
        let states = self.host.block_states();
        let name = states.name(state.block()).ok()?.to_string();
        let replaceable = states.replaceable(state).unwrap_or(false);
        let liquid = self
            .level
            .fluid_state(self.host, pos)
            .map(|f| !f.is_empty())
            .unwrap_or_else(|| {
                matches!(
                    name.as_str(),
                    "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column"
                )
            });
        Some(BridgeBlock::new(name, replaceable, liquid))
    }
}

fn pick_scaffold_source(
    host: &dyn ClientHost,
    player: PlayerRef,
    auto_switch: bool,
) -> Option<(Hand, Option<u8>)> {
    let living = host.living(player.entity())?;
    for hand in [Hand::Main, Hand::Off] {
        if let Some(stack) = living.hand_item(host, hand)
            && let Some(block) = host.item_block(stack.item())
            && host
                .block_states()
                .name(block)
                .is_ok_and(is_scaffold_block)
        {
            return Some((hand, None));
        }
    }
    if !auto_switch {
        return None;
    }
    let cached = SCAFFOLD_HOTBAR_SLOT.load(Ordering::Relaxed);
    if cached < 9 {
        return Some((Hand::Main, Some(cached)));
    }
    None
}

fn tick_scaffold(
    host: &mut dyn ClientHost,
    settings: ScaffoldSettings,
    safe_mode: bool,
    jumping: bool,
) {
    if safe_mode || !settings.enabled || host.is_paused() || !host.playing() || freecam::active() {
        if let Ok(mut guard) = state().lock() {
            guard.scaffold_ctrl.reset();
        }
        return;
    }

    let ready = {
        let Ok(mut guard) = state().lock() else {
            return;
        };
        guard.scaffold_ctrl.tick_cooldown();
        guard.scaffold_ctrl.ready()
    };
    if !ready {
        return;
    }

    let ro: &dyn ClientHost = &*host;
    let Some(player) = ro.local_player() else {
        return;
    };
    if player.is_spectator(ro).unwrap_or(false) {
        return;
    }
    let Some(level) = player.level(ro) else {
        return;
    };
    let entity = player.entity();
    let Some(feet_pos) = entity.position(ro) else {
        return;
    };
    let Some([bmin, bmax]) = entity
        .bounding_box(ro)
        .or_else(|| Some(fallback_player_box(feet_pos)))
    else {
        return;
    };
    let Some((hand, switch_slot)) = pick_scaffold_source(ro, player, settings.auto_switch) else {
        return;
    };

    let on_ground = entity.on_ground(ro).unwrap_or(false);
    let target_y = {
        let Ok(mut guard) = state().lock() else {
            return;
        };
        guard
            .scaffold_ctrl
            .target_y(settings, feet_pos[1], on_ground, jumping)
    };

    let world = ClientBlockWorld { host: ro, level };
    let Some(hit) = find_placement(&world, feet_pos, target_y, BridgeAabb::new(bmin, bmax)) else {
        return;
    };

    let current_slot = player.selected_slot(ro).map(|s| s as u8);
    if let Some(slot) = switch_slot
        && current_slot != Some(slot)
    {
        if host.select_hotbar_slot(slot).is_err() {
            return;
        }
        if let Ok(carried_id) = Identifier::parse("minecraft:set_carried_item") {
            let _ = host.send_packet(ServerboundPlayPacket::new(
                carried_id,
                encode_set_carried_item(slot),
            ));
        }
    }

    let Ok(use_id) = Identifier::parse("minecraft:use_item_on") else {
        return;
    };
    let place_pkt = ServerboundPlayPacket::new(
        use_id,
        bridging::support::encode_use_item_on(hand, hit.support_pos, hit.face, 0),
    );
    if host.send_packet(place_pkt).is_ok() {
        if settings.swing_hand
            && let Ok(swing_id) = Identifier::parse("minecraft:swing")
        {
            let _ = host.send_packet(ServerboundPlayPacket::new(
                swing_id,
                bridging::support::encode_swing(hand),
            ));
        }
        if let Ok(mut guard) = state().lock() {
            guard.scaffold_ctrl.on_placed(settings);
        }
    }
}

fn map_fog_kind(fog_type: FogType) -> FogKind {
    match fog_type {
        FogType::Atmospheric => FogKind::Atmospheric,
        FogType::Water => FogKind::Water,
        FogType::Lava => FogKind::Lava,
        FogType::PowderSnow => FogKind::PowderSnow,
    }
}

fn refresh_player_nick_colors(
    host: &dyn ClientHost,
    by_id: &mut HashMap<u32, u32>,
    by_name: &mut HashMap<String, u32>,
) {
    by_id.clear();
    by_name.clear();
    if let Some(tab) = host.client_session().client_tab_list() {
        for entry in tab.entries {
            if let Some(rgb) = extract_nickname_color(&entry.display, &entry.name) {
                if let Some(p) = host.player(entry.uuid) {
                    by_id.insert(p.entity().id(), rgb);
                }
                by_name.insert(entry.name.to_ascii_lowercase(), rgb);
            }
        }
    }
}

fn draw_player_esp(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    esp: EspSettings,
    seen_players: &HashSet<u32>,
) {
    if !esp.enabled || (!esp.show_box && !esp.show_fill && !esp.show_tracers) {
        return;
    }
    let Some(local_player) = host.local_player() else {
        return;
    };
    let Some(level) = local_player.level(host) else {
        return;
    };
    let local_entity = local_player.entity();
    let cam_pos = event.view.camera;

    let mut tab_names = HashSet::new();
    let mut tab_player_ids = HashSet::new();
    let mut tab_colors_by_id: HashMap<u32, u32> = HashMap::new();
    let mut tab_colors_by_name: HashMap<String, u32> = HashMap::new();
    if let Some(tab) = host.client_session().client_tab_list() {
        for entry in tab.entries {
            let nick_rgb = if esp.inherit_nick_color {
                extract_nickname_color(&entry.display, &entry.name)
            } else {
                None
            };
            if let Some(p) = host.player(entry.uuid) {
                let pid = p.entity().id();
                tab_player_ids.insert(pid);
                if let Some(rgb) = nick_rgb {
                    tab_colors_by_id.insert(pid, rgb);
                }
            }
            if let Some(rgb) = nick_rgb {
                tab_colors_by_name.insert(entry.name.to_ascii_lowercase(), rgb);
            }
            tab_names.insert(entry.name);
        }
    }

    let r = esp.range;
    let scan_min = [cam_pos[0] - r, cam_pos[1] - r, cam_pos[2] - r];
    let scan_max = [cam_pos[0] + r, cam_pos[1] + r, cam_pos[2] + r];
    let Some(entities) = level.entities_in(host, scan_min, scan_max) else {
        return;
    };

    let depth = if esp.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };

    let tracer_from = if esp.show_tracers {
        host.camera()
            .map(|c| tracer_origin(cam_pos, c.yaw, c.pitch))
    } else {
        None
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();
    let mut drawn_ids: HashSet<u32> = HashSet::new();

    for entity in entities {
        let eid = entity.id();
        if !drawn_ids.insert(eid) {
            continue;
        }
        let is_local = entity == local_entity;
        if is_local && !esp.show_self {
            continue;
        }
        let is_player = is_local
            || tab_player_ids.contains(&eid)
            || seen_players.contains(&eid)
            || entity
                .kind(host)
                .is_some_and(|k| k.id(host) == PLAYER_KIND_ID)
            || entity
                .name(host)
                .is_some_and(|name| tab_names.contains(&name));
        if !is_player {
            continue;
        }

        let Some([bmin, bmax]) = entity
            .bounding_box(host)
            .or_else(|| entity.position(host).map(fallback_player_box))
        else {
            continue;
        };

        let center = box_center(bmin, bmax);
        if !within_range(cam_pos, center, r) {
            continue;
        }

        let sneaking = entity.is_shift_key_down(host) == Some(true);
        let nick_color = if esp.inherit_nick_color {
            tab_colors_by_id.get(&eid).copied().or_else(|| {
                entity.name(host).and_then(|name| {
                    tab_colors_by_name
                        .get(&name.to_ascii_lowercase())
                        .copied()
                        .or_else(|| extract_legacy_color(&name, &name))
                })
            })
        } else {
            None
        };
        let rgb = esp.rgb_for_player(sneaking, nick_color);

        if esp.show_fill && esp.fill_alpha > 0.0 && quad_budget >= 6 {
            let fill_color = pack_argb(rgb, esp.fill_alpha);
            for corners in box_faces(bmin, bmax) {
                quads.push(WorldQuad::new(corners, fill_color, depth));
            }
            quad_budget -= 6;
        }

        if esp.show_box && line_budget >= 12 {
            let edge_color = pack_argb(rgb, 1.0);
            for (from, to) in box_edges(bmin, bmax) {
                lines.push(WorldLine::new(from, to, edge_color, esp.line_width, depth));
            }
            line_budget -= 12;
        }

        if let Some(origin) = tracer_from
            && !is_local
            && line_budget >= 1
        {
            let tracer_color = pack_argb(rgb, 0.9);
            lines.push(WorldLine::new(
                origin,
                center,
                tracer_color,
                esp.line_width,
                depth,
            ));
            line_budget -= 1;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_mob_esp(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    cfg: MobEspSettings,
) {
    if !cfg.enabled || (!cfg.show_box && !cfg.show_fill && !cfg.show_tracers) {
        return;
    }
    let Some(local_player) = host.local_player() else {
        return;
    };
    let Some(level) = local_player.level(host) else {
        return;
    };
    let local_entity = local_player.entity();
    let cam_pos = event.view.camera;
    let r = cfg.range;
    let scan_min = [cam_pos[0] - r, cam_pos[1] - r, cam_pos[2] - r];
    let scan_max = [cam_pos[0] + r, cam_pos[1] + r, cam_pos[2] + r];
    let Some(entities) = level.entities_in(host, scan_min, scan_max) else {
        return;
    };

    let depth = if cfg.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };
    let tracer_from = if cfg.show_tracers {
        host.camera()
            .map(|c| tracer_origin(cam_pos, c.yaw, c.pitch))
    } else {
        None
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();
    let mut drawn_ids: HashSet<u32> = HashSet::new();

    for entity in entities {
        let eid = entity.id();
        if entity == local_entity || !drawn_ids.insert(eid) {
            continue;
        }
        let Some(kind) = entity.kind(host) else {
            continue;
        };
        let kind_id = kind.id(host);
        let Some(cat) = classify_entity_kind(&kind_id) else {
            continue;
        };
        if !cfg.includes(cat) {
            continue;
        }
        let Some([bmin, bmax]) = entity.bounding_box(host).or_else(|| {
            entity.position(host).map(|p| {
                (
                    [p[0] - 0.35, p[1], p[2] - 0.35],
                    [p[0] + 0.35, p[1] + 1.0, p[2] + 0.35],
                )
            })
            .map(|(a, b)| [a, b])
        }) else {
            continue;
        };
        let center = box_center(bmin, bmax);
        if !within_range(cam_pos, center, r) {
            continue;
        }
        let rgb = cfg.color_for(cat);

        if cfg.show_fill && cfg.fill_alpha > 0.0 && quad_budget >= 6 {
            let fill_color = pack_argb(rgb, cfg.fill_alpha);
            for corners in box_faces(bmin, bmax) {
                quads.push(WorldQuad::new(corners, fill_color, depth));
            }
            quad_budget -= 6;
        }

        if cfg.show_box && line_budget >= 12 {
            let edge_color = pack_argb(rgb, 1.0);
            for (from, to) in box_edges(bmin, bmax) {
                lines.push(WorldLine::new(from, to, edge_color, cfg.line_width, depth));
            }
            line_budget -= 12;
        }

        if let Some(origin) = tracer_from
            && line_budget >= 1
        {
            let tracer_color = pack_argb(rgb, 0.85);
            lines.push(WorldLine::new(
                origin,
                center,
                tracer_color,
                cfg.line_width,
                depth,
            ));
            line_budget -= 1;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_chunk_borders(
    event: &mut RenderLevelStageEvent<'_>,
    cfg: ChunkBordersSettings,
    player_pos: [f64; 3],
) {
    if !cfg.enabled {
        return;
    }
    let segments = build_border_segments(player_pos, cfg, -64, 320);
    if segments.is_empty() {
        return;
    }
    let depth = if cfg.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };
    let usage = event.draw.usage();
    let budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    if budget == 0 {
        return;
    }
    let lines: Vec<WorldLine> = segments
        .into_iter()
        .take(budget)
        .map(|s| WorldLine::new(s.from, s.to, pack_argb(s.rgb, s.alpha), cfg.line_width, depth))
        .collect();
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_shulker_preview(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    stack: &mod_api::ItemStack,
    cfg: ShulkerViewSettings,
    use_mono: bool,
    place: mod_api::TooltipPlace,
    screen_w: i32,
    screen_h: i32,
) {
    if !cfg.enabled {
        return;
    }
    let item_id = stack.item().id(host);
    if !is_shulker_box_id(&item_id) {
        return;
    }
    let slots = extract_shulker_slots(host, stack);
    let occupied = slots.iter().filter(|s| s.is_some()).count();
    if occupied == 0 && !cfg.show_empty {
        return;
    }

    const PAD: f32 = 5.0;
    const HEADER_H: f32 = 14.0;
    const CELL: f32 = 18.0;
    let grid_w = (SHULKER_COLS as f32) * CELL;
    let grid_h = (SHULKER_ROWS as f32) * CELL;
    let box_w = grid_w + PAD * 2.0;
    let box_h = HEADER_H + grid_h + PAD * 2.0;

    let [bx, by] = compute_shulker_box_origin(
        place.x as f32,
        place.y as f32,
        box_w,
        box_h,
        screen_w.max(320) as f32,
        screen_h.max(240) as f32,
    );

    let accent_rgb = if cfg.color_tint {
        shulker_accent_rgb(&item_id)
    } else {
        0x0038_BDF8
    };
    let accent = 0xFF00_0000 | accent_rgb;

    // Shadow, border, dark glass body, and colored top accent bar
    draw.fill([bx + 2.0, by + 2.0, box_w, box_h], 0x6600_0000);
    draw.fill([bx - 1.0, by - 1.0, box_w + 2.0, box_h + 2.0], 0xFF28_3548);
    draw.fill([bx, by, box_w, box_h], 0xEE0F_141E);
    draw.fill_gradient([bx, by, box_w, HEADER_H], 0xFF18_2130, 0xFF12_1926);
    draw.fill([bx, by, box_w, 2.0], accent);
    draw.fill([bx, by + HEADER_H - 1.0, box_w, 1.0], 0xFF21_2C3E);

    let raw_title = host.hover_name(stack);
    let title = if raw_title.is_empty() {
        "Shulker Box".to_owned()
    } else if raw_title.chars().count() > 20 {
        let truncated: String = raw_title.chars().take(19).collect();
        format!("{truncated}...")
    } else {
        raw_title
    };
    draw_gui_text(draw, use_mono, &title, [bx + PAD, by + 4.0], 0xFFF8_FAFC, true);

    let count_str = format!("{occupied}/{SHULKER_SLOTS}");
    let cw = measure_gui_text(host, draw, use_mono, &count_str);
    draw_gui_text(
        draw,
        use_mono,
        &count_str,
        [bx + box_w - PAD - cw, by + 4.0],
        accent,
        false,
    );

    // 9x3 item grid
    let gx0 = bx + PAD;
    let gy0 = by + HEADER_H + PAD;
    for (idx, maybe_item) in slots.iter().enumerate() {
        let col = (idx % SHULKER_COLS) as f32;
        let row = (idx / SHULKER_COLS) as f32;
        let cx = gx0 + col * CELL;
        let cy = gy0 + row * CELL;
        // Recessed slot background
        draw.fill([cx, cy, CELL - 1.0, CELL - 1.0], 0xCC18_202E);
        draw.fill([cx, cy, CELL - 1.0, 1.0], 0xFF0A_0E15);
        draw.fill([cx, cy, 1.0, CELL - 1.0], 0xFF0A_0E15);
        if let Some(slot_stack) = maybe_item {
            let icon_at = [cx + 0.5, cy + 0.5];
            let _ = draw.item_stack(slot_stack, icon_at, 16.0);
            if cfg.show_decorations {
                draw.gui_draw_item_decorations_with(slot_stack, icon_at, None);
            }
        }
    }
}

fn beacon_side_faces(cx: f64, cz: f64, y0: f64, y1: f64, r: f64) -> [[[f64; 3]; 4]; 4] {
    let x0 = cx - r;
    let x1 = cx + r;
    let z0 = cz - r;
    let z1 = cz + r;
    [
        [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]],
        [[x1, y0, z1], [x0, y0, z1], [x0, y1, z1], [x1, y1, z1]],
        [[x0, y0, z1], [x0, y0, z0], [x0, y1, z0], [x0, y1, z1]],
        [[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]],
    ]
}

fn draw_elytra_esp(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    cfg: ElytraSettings,
    targets: &[RenderTarget],
) {
    if !cfg.enabled
        || targets.is_empty()
        || (!cfg.show_box && !cfg.show_beacon && !cfg.show_tracers)
    {
        return;
    }

    let cam_pos = event.view.camera;
    let camera_far = f64::from(f32::from_bits(CAMERA_FAR_BITS.load(Ordering::Relaxed)));
    let safe_far = (camera_far * 0.78).clamp(96.0, 1600.0);
    let depth = if cfg.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };

    let tracer_from = if cfg.show_tracers {
        host.camera()
            .map(|c| tracer_origin(cam_pos, c.yaw, c.pitch))
    } else {
        None
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();

    for target in targets {
        if target.dist_horiz > cfg.range {
            continue;
        }

        let rgb = cfg.color_for(target.kind);
        let [bmin, bmax] = target.bounds;
        let center = box_center(bmin, bmax);
        let (draw_center, is_distant) = project_within_far(cam_pos, center, safe_far);

        if cfg.show_box {
            let (box_min, box_max) = if is_distant {
                // Draw a crisp horizon beacon box along the exact ray when target is beyond GPU far clip.
                let half = match target.kind {
                    SiteKind::Elytra => 3.5,
                    SiteKind::EndShip => 4.0,
                    SiteKind::EndCity => 4.5,
                    SiteKind::Predicted => 3.5,
                };
                (
                    [
                        draw_center[0] - half,
                        draw_center[1] - half,
                        draw_center[2] - half,
                    ],
                    [
                        draw_center[0] + half,
                        draw_center[1] + half,
                        draw_center[2] + half,
                    ],
                )
            } else {
                (bmin, bmax)
            };

            let fill_alpha = match target.kind {
                SiteKind::Elytra => 0.26,
                SiteKind::EndShip => 0.18,
                SiteKind::EndCity => 0.11,
                SiteKind::Predicted => 0.10,
            };
            if quad_budget >= 6 {
                let fill_color = pack_argb(rgb, fill_alpha);
                for corners in box_faces(box_min, box_max) {
                    quads.push(WorldQuad::new(corners, fill_color, depth));
                }
                quad_budget -= 6;
            }

            if line_budget >= 12 {
                let edge_alpha = if target.kind == SiteKind::Predicted {
                    0.80
                } else {
                    1.0
                };
                let edge_color = pack_argb(rgb, edge_alpha);
                for (from, to) in box_edges(box_min, box_max) {
                    lines.push(WorldLine::new(from, to, edge_color, cfg.line_width, depth));
                }
                line_budget -= 12;
            }
        }

        if cfg.show_beacon {
            let (base_radius, beam_alpha): (f64, f32) = match target.kind {
                SiteKind::Elytra => (0.35, 0.24),
                SiteKind::EndShip => (0.55, 0.18),
                SiteKind::EndCity => (0.75, 0.14),
                SiteKind::Predicted => (0.65, 0.12),
            };
            let (bx, bz, y0, y1, radius) = if is_distant {
                // Keep projected pillar comfortably inside the far clip sphere while remaining tall on the horizon.
                let half_h = (safe_far * 0.28).clamp(32.0, 120.0);
                let y0 = (draw_center[1] - half_h * 0.45).max(-32.0);
                let y1 = (draw_center[1] + half_h).min(ELYTRA_BEACON_TOP_Y + 64.0);
                (
                    draw_center[0],
                    draw_center[2],
                    y0,
                    y1,
                    (base_radius * 2.2).max(1.2),
                )
            } else {
                (
                    center[0],
                    center[2],
                    bmin[1].min(center[1]),
                    bmax[1].max(ELYTRA_BEACON_TOP_Y),
                    base_radius,
                )
            };

            if quad_budget >= 4 {
                let beam_color = pack_argb(rgb, beam_alpha);
                for corners in beacon_side_faces(bx, bz, y0, y1, radius) {
                    quads.push(WorldQuad::new(corners, beam_color, depth));
                }
                quad_budget -= 4;
            }
            if line_budget >= 1 {
                let core_alpha = if target.kind == SiteKind::Predicted {
                    0.75
                } else {
                    0.95
                };
                let core_color = pack_argb(rgb, core_alpha);
                lines.push(WorldLine::new(
                    [bx, y0, bz],
                    [bx, y1, bz],
                    core_color,
                    (cfg.line_width * 1.15).min(6.0),
                    depth,
                ));
                line_budget -= 1;
            }
        }

        if let Some(origin) = tracer_from
            && line_budget >= 1
        {
            let tracer_alpha = if target.kind == SiteKind::Predicted {
                0.70
            } else {
                0.92
            };
            let tracer_color = pack_argb(rgb, tracer_alpha);
            lines.push(WorldLine::new(
                origin,
                draw_center,
                tracer_color,
                cfg.line_width,
                depth,
            ));
            line_budget -= 1;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_block_esp(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    cfg: BlockEspSettings,
    targets: &[BlockEspTarget],
) {
    if !cfg.enabled
        || targets.is_empty()
        || (!cfg.show_box && !cfg.show_fill && !cfg.show_tracers)
    {
        return;
    }

    let cam_pos = event.view.camera;
    let depth = if cfg.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };

    let tracer_from = if cfg.show_tracers {
        host.camera()
            .map(|c| tracer_origin(cam_pos, c.yaw, c.pitch))
    } else {
        None
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();
    let mut tracers_drawn = 0usize;

    for target in targets {
        let rgb = cfg.color_for(target.category);
        let pad = 0.002;
        let bmin = [
            f64::from(target.pos[0]) - pad,
            f64::from(target.pos[1]) - pad,
            f64::from(target.pos[2]) - pad,
        ];
        let bmax = [
            f64::from(target.pos[0] + 1) + pad,
            f64::from(target.pos[1] + 1) + pad,
            f64::from(target.pos[2] + 1) + pad,
        ];

        if cfg.show_fill && cfg.fill_alpha > 0.0 && quad_budget >= 6 {
            let fill_color = pack_argb(rgb, cfg.fill_alpha);
            for corners in box_faces(bmin, bmax) {
                quads.push(WorldQuad::new(corners, fill_color, depth));
            }
            quad_budget -= 6;
        }

        if cfg.show_box && line_budget >= 12 {
            let edge_color = pack_argb(rgb, 0.95);
            for (from, to) in box_edges(bmin, bmax) {
                lines.push(WorldLine::new(from, to, edge_color, cfg.line_width, depth));
            }
            line_budget -= 12;
        }

        if let Some(origin) = tracer_from
            && tracers_drawn < BLOCK_ESP_MAX_TRACERS
            && line_budget >= 1
        {
            let center = box_center(bmin, bmax);
            let tracer_color = pack_argb(rgb, 0.85);
            lines.push(WorldLine::new(
                origin,
                center,
                tracer_color,
                cfg.line_width,
                depth,
            ));
            line_budget -= 1;
            tracers_drawn += 1;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_newchunks(
    event: &mut RenderLevelStageEvent<'_>,
    cfg: NewChunksSettings,
    player_y: f64,
    targets: &[ChunkRenderTarget],
) {
    if !cfg.enabled || targets.is_empty() || (!cfg.show_fill && !cfg.show_outline) {
        return;
    }

    let y = NewChunksTracker::resolved_render_y(cfg, player_y);
    let cam_above = event.view.camera[1] >= y;
    let depth = if cfg.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut quads: Vec<WorldQuad> = Vec::new();
    let mut lines: Vec<WorldLine> = Vec::new();

    for target in targets {
        let rgb = match target.age {
            ChunkAge::New => cfg.new_color,
            ChunkAge::Old => cfg.old_color,
        };
        let x0 = f64::from(target.chunk.0 * 16);
        let z0 = f64::from(target.chunk.1 * 16);
        let x1 = x0 + 16.0;
        let z1 = z0 + 16.0;

        let p00 = [x0, y, z0];
        let p01 = [x0, y, z1];
        let p11 = [x1, y, z1];
        let p10 = [x1, y, z0];

        if cfg.show_fill && cfg.fill_alpha > 0.0 && quad_budget >= 1 {
            let fill_color = pack_argb(rgb, cfg.fill_alpha);
            let corners = if cam_above {
                [p00, p01, p11, p10]
            } else {
                [p01, p00, p10, p11]
            };
            quads.push(WorldQuad::new(corners, fill_color, depth));
            quad_budget -= 1;
        }

        if cfg.show_outline && line_budget >= 4 {
            let edge_color = pack_argb(rgb, 0.92);
            lines.push(WorldLine::new(p00, p10, edge_color, cfg.line_width, depth));
            lines.push(WorldLine::new(p10, p11, edge_color, cfg.line_width, depth));
            lines.push(WorldLine::new(p11, p01, edge_color, cfg.line_width, depth));
            lines.push(WorldLine::new(p01, p00, edge_color, cfg.line_width, depth));
            line_budget -= 4;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_elytra_hud(
    ctx: &mut dyn DrawContext,
    cfg: ElytraSettings,
    counts: (usize, usize, usize),
    has_seed: bool,
    origin: [f64; 3],
    camera_yaw: f32,
    targets: &[RenderTarget],
) {
    const HUD_BG: u32 = 0xD810_151E;
    const HUD_BORDER: u32 = 0xFF28_3447;
    const HUD_HEADER_TOP: u32 = 0xEE16_1E2B;
    const HUD_HEADER_BOT: u32 = 0xEE12_1824;
    const HUD_ACCENT: u32 = 0xFF00_F5FF;
    const TEXT_PRIMARY: u32 = 0xFFF8_FAFC;
    const TEXT_MUTED: u32 = 0xFF94_A3B8;
    const TEXT_DIM: u32 = 0xFF64_748B;

    let (elytras, ships, cities) = counts;
    let title = "ELYTRA FINDER";
    let summary = if has_seed {
        format!("{elytras}E {ships}S {cities}C | SEED")
    } else {
        format!("{elytras}E {ships}S {cities}C")
    };

    let rows: Vec<(u32, &'static str, String, String, String)> = targets
        .iter()
        .take(ELYTRA_HUD_MAX_ROWS)
        .map(|t| {
            let color = pack_argb(cfg.color_for(t.kind), 1.0);
            let tag = t.kind.short_tag();
            let coords = if t.kind == SiteKind::Predicted {
                format!("{}, ~{}, {}", t.pos[0], t.pos[1], t.pos[2])
            } else {
                format!("{}, {}, {}", t.pos[0], t.pos[1], t.pos[2])
            };
            let dist = format!("{}m", t.dist_horiz.round() as i32);
            let dx = f64::from(t.pos[0]) + 0.5 - origin[0];
            let dz = f64::from(t.pos[2]) + 0.5 - origin[2];
            let (arrow, turn) = relative_bearing(camera_yaw, dx, dz);
            let bearing = format!("{arrow} {turn}");
            (color, tag, coords, dist, bearing)
        })
        .collect();

    let pad = 6.0f32;
    let header_h = 18.0f32;
    let row_h = 13.0f32;

    let empty_msg = if has_seed {
        "Scanning outer End islands..."
    } else {
        "Scanning chunks (set seed in config for distant)"
    };

    let header_w = ctx.text_width(title) + 12.0 + ctx.text_width(&summary);
    let mut content_w = header_w.max(216.0);
    if rows.is_empty() {
        content_w = content_w.max(ctx.text_width(empty_msg));
    } else {
        for (_, tag, coords, dist, bearing) in &rows {
            let w = ctx.text_width(tag).max(38.0)
                + 8.0
                + ctx.text_width(coords)
                + 10.0
                + ctx.text_width(dist)
                + 8.0
                + ctx.text_width(bearing);
            content_w = content_w.max(w);
        }
    }

    let box_w = (content_w + pad * 2.0).min(330.0);
    let body_rows = rows.len().max(1) as f32;
    let box_h = header_h + pad + body_rows * row_h + pad * 0.6;
    let x = 8.0f32;
    let y = 8.0f32;

    // Outer border & background
    ctx.fill([x - 1.0, y - 1.0, box_w + 2.0, box_h + 2.0], HUD_BORDER);
    ctx.fill([x, y, box_w, box_h], HUD_BG);
    ctx.fill_gradient([x, y, box_w, header_h], HUD_HEADER_TOP, HUD_HEADER_BOT);
    ctx.fill([x, y, box_w, 1.5], HUD_ACCENT);

    // Header text
    ctx.text(title, [x + pad, y + 5.0], HUD_ACCENT, true);
    let sum_w = ctx.text_width(&summary);
    ctx.text(&summary, [x + box_w - pad - sum_w, y + 5.0], TEXT_MUTED, true);

    let mut cy = y + header_h + pad * 0.7;
    if rows.is_empty() {
        ctx.text(empty_msg, [x + pad, cy + 1.0], TEXT_DIM, true);
        return;
    }

    for (color, tag, coords, dist, bearing) in &rows {
        let badge_w = 38.0f32;
        ctx.fill([x + pad, cy, badge_w, 10.5], (*color & 0x00FF_FFFF) | 0x2A00_0000);
        ctx.fill([x + pad, cy, 2.0, 10.5], *color);
        ctx.text(tag, [x + pad + 4.0, cy + 1.5], *color, true);

        ctx.text(coords, [x + pad + badge_w + 5.0, cy + 1.5], TEXT_PRIMARY, true);

        let bearing_w = ctx.text_width(bearing);
        let dist_w = ctx.text_width(dist);
        let bearing_x = x + box_w - pad - bearing_w;
        let dist_x = bearing_x - 8.0 - dist_w;
        ctx.text(dist, [dist_x, cy + 1.5], TEXT_MUTED, true);
        ctx.text(bearing, [bearing_x, cy + 1.5], HUD_ACCENT, true);

        cy += row_h;
    }
}

fn draw_waypoints_world(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    cfg: WaypointSettings,
    waypoints: &[ResolvedWaypoint],
) {
    if !cfg.enabled
        || waypoints.is_empty()
        || (!cfg.show_beacon && !cfg.show_box && !cfg.show_tracers)
    {
        return;
    }

    let cam_pos = event.view.camera;
    let camera_far = f64::from(f32::from_bits(CAMERA_FAR_BITS.load(Ordering::Relaxed)));
    let safe_far = (camera_far * 0.78).clamp(96.0, 1600.0);
    let depth = if cfg.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };

    let tracer_from = if cfg.show_tracers {
        host.camera()
            .map(|c| tracer_origin(cam_pos, c.yaw, c.pitch))
    } else {
        None
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();

    for wp in waypoints {
        let (draw_center, is_distant) = project_within_far(cam_pos, wp.world_pos, safe_far);
        let rgb = wp.color;

        if cfg.show_box {
            let half = if is_distant { 2.2 } else { 0.5 };
            let bmin = [
                draw_center[0] - half,
                draw_center[1] - half,
                draw_center[2] - half,
            ];
            let bmax = [
                draw_center[0] + half,
                draw_center[1] + half,
                draw_center[2] + half,
            ];
            if quad_budget >= 6 {
                let fill_color = pack_argb(rgb, 0.22);
                for corners in box_faces(bmin, bmax) {
                    quads.push(WorldQuad::new(corners, fill_color, depth));
                }
                quad_budget -= 6;
            }
            if line_budget >= 12 {
                let edge_color = pack_argb(rgb, 1.0);
                for (from, to) in box_edges(bmin, bmax) {
                    lines.push(WorldLine::new(from, to, edge_color, cfg.line_width, depth));
                }
                line_budget -= 12;
            }
        }

        if cfg.show_beacon {
            let y0 = -64.0f64;
            let y1 = 320.0f64;
            if line_budget >= 1 {
                lines.push(WorldLine::new(
                    [draw_center[0], y0, draw_center[2]],
                    [draw_center[0], y1, draw_center[2]],
                    pack_argb(rgb, 0.90),
                    (cfg.line_width + 0.6).min(5.0),
                    depth,
                ));
                line_budget -= 1;
            }
            if quad_budget >= 4 {
                let draw_dist = ((draw_center[0] - cam_pos[0]).powi(2)
                    + (draw_center[2] - cam_pos[2]).powi(2))
                .sqrt();
                let r = if is_distant {
                    (draw_dist * 0.0045).clamp(0.45, 2.2)
                } else {
                    (draw_dist * 0.003).clamp(0.16, 0.9)
                };
                let cx = draw_center[0];
                let cz = draw_center[2];
                let col = pack_argb(rgb, 0.14);
                let faces = [
                    [
                        [cx - r, y0, cz - r],
                        [cx + r, y0, cz - r],
                        [cx + r, y1, cz - r],
                        [cx - r, y1, cz - r],
                    ],
                    [
                        [cx + r, y0, cz + r],
                        [cx - r, y0, cz + r],
                        [cx - r, y1, cz + r],
                        [cx + r, y1, cz + r],
                    ],
                    [
                        [cx - r, y0, cz + r],
                        [cx - r, y0, cz - r],
                        [cx - r, y1, cz - r],
                        [cx - r, y1, cz + r],
                    ],
                    [
                        [cx + r, y0, cz - r],
                        [cx + r, y0, cz + r],
                        [cx + r, y1, cz + r],
                        [cx + r, y1, cz - r],
                    ],
                ];
                for corners in faces {
                    quads.push(WorldQuad::new(corners, col, depth));
                }
                quad_budget -= 4;
            }
        }

        if let Some(from) = tracer_from
            && line_budget >= 1
        {
            lines.push(WorldLine::new(
                from,
                draw_center,
                pack_argb(rgb, 0.85),
                cfg.line_width,
                WorldDepth::ThroughWalls,
            ));
            line_budget -= 1;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn draw_waypoints_labels(
    host: &dyn ClientHost,
    ctx: &mut dyn DrawContext,
    cfg: WaypointSettings,
    cam_pos: [f64; 3],
    waypoints: &[ResolvedWaypoint],
) {
    if !cfg.enabled || !cfg.show_labels || waypoints.is_empty() {
        return;
    }
    let size = ctx.size();
    let sw = size[0];
    let sh = size[1];
    if sw <= 1.0 || sh <= 1.0 {
        return;
    }

    let camera_far = f64::from(f32::from_bits(CAMERA_FAR_BITS.load(Ordering::Relaxed)));
    let safe_far = (camera_far * 0.78).clamp(96.0, 1600.0);

    // Draw farthest-first so closer waypoint labels render on top.
    for wp in waypoints.iter().rev() {
        let target_anchor = [wp.world_pos[0], wp.world_pos[1] + 1.4, wp.world_pos[2]];
        let (projected_anchor, _) = project_within_far(cam_pos, target_anchor, safe_far);
        let Some(ndc) = host.project(projected_anchor) else {
            continue;
        };
        let sx = (ndc[0] + 1.0) * 0.5 * sw;
        let sy = (1.0 - ndc[1]) * 0.5 * sh;
        if sx < -100.0 || sx > sw + 100.0 || sy < -50.0 || sy > sh + 50.0 {
            continue;
        }

        let dist_i = wp.dist.round() as i64;
        let line1 = match wp.cross_dim_tag {
            Some(tag) => format!("{} [{tag}] ({dist_i}m)", wp.name),
            None => format!("{} ({dist_i}m)", wp.name),
        };
        let line2 = if cfg.show_coords {
            Some(format!("{}, {}, {}", wp.coords[0], wp.coords[1], wp.coords[2]))
        } else {
            None
        };

        let w1 = ctx.text_width(&line1);
        let w2 = line2.as_deref().map(|s| ctx.text_width(s)).unwrap_or(0.0);
        let pad_x = 5.0f32;
        let pad_y = 3.0f32;
        let box_w = w1.max(w2) + pad_x * 2.0 + 3.0;
        let box_h = if line2.is_some() { 22.0 } else { 13.0 };

        let bx = (sx - box_w * 0.5).floor();
        let by = (sy - box_h).floor();

        let accent = 0xFF00_0000 | (wp.color & 0x00FF_FFFF);
        ctx.fill([bx - 1.0, by - 1.0, box_w + 2.0, box_h + 2.0], 0xAA0B_0F16);
        ctx.fill([bx, by, box_w, box_h], 0xCC10_151E);
        ctx.fill([bx, by, 2.5, box_h], accent);

        ctx.text(&line1, [bx + 3.0 + pad_x, by + pad_y], 0xFFF8_FAFC, true);
        if let Some(ref l2) = line2 {
            ctx.text(l2, [bx + 3.0 + pad_x, by + pad_y + 10.0], 0xFF94_A3B8, true);
        }
    }
}

fn handle_waypoint_chat_command(host: &mut dyn ClientHost, cmd: WpCommand) {
    match cmd {
        WpCommand::Help => {
            let lines = [
                "[Souvenir] Waypoint commands:",
                "  .wp add [name] [x y z] - Add waypoint (defaults to your position)",
                "  .wp del <name>         - Delete waypoint (auto-backed up first)",
                "  .wp toggle <name>      - Show/hide waypoint",
                "  .wp list               - List saved waypoints & coordinates",
                "  .wp backup             - Save timestamped coords backup file now",
                "  .wp restore            - Restore missing waypoints from backup",
            ];
            for line in lines {
                let _ = host.chat_line(Text::literal(line));
            }
        }
        WpCommand::Add { name, coords } => {
            let pos = coords.or_else(|| current_player_block_pos(&*host));
            let Some(pos) = pos else {
                let _ = host.chat_line(Text::literal("[Souvenir] Cannot determine position."));
                return;
            };
            let msg = if let Ok(mut guard) = state().lock() {
                ensure_config_loaded(&*host, &mut guard);
                sync_waypoint_world(&*host, &mut guard);
                let color = guard.cfg.waypoints.default_color;
                let wp = guard
                    .waypoints
                    .add(name.as_deref(), pos, color, unix_now_secs());
                save_waypoints_and_coords(&*host, &guard.waypoints, true);
                format!(
                    "[Souvenir] Added waypoint '{}' at {}, {}, {} [{}] (saved & backed up)",
                    wp.name,
                    wp.x,
                    wp.y,
                    wp.z,
                    Waypoint::dim_short_tag(&wp.dimension)
                )
            } else {
                return;
            };
            let _ = host.chat_line(Text::literal(msg));
        }
        WpCommand::Remove(name) => {
            let msg = if let Ok(mut guard) = state().lock() {
                ensure_config_loaded(&*host, &mut guard);
                let toml = guard.waypoints.to_toml();
                let _ = host
                    .config_files()
                    .write(&waypoints_backup_path(), toml.as_bytes());
                if let Some(removed) = guard.waypoints.remove_by_name(&name) {
                    save_waypoints_and_coords(&*host, &guard.waypoints, false);
                    format!(
                        "[Souvenir] Removed waypoint '{}' ({}, {}, {}). Use .wp restore to undo.",
                        removed.name, removed.x, removed.y, removed.z
                    )
                } else {
                    format!("[Souvenir] No waypoint named '{name}' found.")
                }
            } else {
                return;
            };
            let _ = host.chat_line(Text::literal(msg));
        }
        WpCommand::Toggle(name) => {
            let msg = if let Ok(mut guard) = state().lock() {
                ensure_config_loaded(&*host, &mut guard);
                if let Some((actual, vis)) = guard.waypoints.toggle_by_name(&name) {
                    save_waypoints_and_coords(&*host, &guard.waypoints, false);
                    format!(
                        "[Souvenir] Waypoint '{actual}': {}",
                        if vis { "SHOWN" } else { "HIDDEN" }
                    )
                } else {
                    format!("[Souvenir] No waypoint named '{name}' found.")
                }
            } else {
                return;
            };
            let _ = host.chat_line(Text::literal(msg));
        }
        WpCommand::List => {
            let origin = current_player_pos(&*host);
            let lines: Vec<String> = if let Ok(mut guard) = state().lock() {
                ensure_config_loaded(&*host, &mut guard);
                sync_waypoint_world(&*host, &mut guard);
                let entries = guard.waypoints.panel_entries(guard.cfg.waypoints, origin);
                if entries.is_empty() {
                    vec!["[Souvenir] No waypoints saved for this world yet.".to_owned()]
                } else {
                    let mut out = vec![format!(
                        "[Souvenir] Waypoints ({} shown, {} total):",
                        entries.len(),
                        guard.waypoints.len()
                    )];
                    for e in entries.into_iter().take(20) {
                        let vis = if e.visible { "" } else { " [HIDDEN]" };
                        out.push(format!(
                            "  - {} [{}] {} ({}){vis}",
                            e.name, e.dim_tag, e.coords, e.dist
                        ));
                    }
                    out
                }
            } else {
                return;
            };
            for line in lines {
                let _ = host.chat_line(Text::literal(line));
            }
        }
        WpCommand::Backup => {
            let msg = if let Ok(mut guard) = state().lock() {
                ensure_config_loaded(&*host, &mut guard);
                match backup_waypoints_snapshot(&*host, &guard.waypoints) {
                    Ok((toml_p, txt_p)) => format!(
                        "[Souvenir] Backed up {} waypoint(s) to config/{txt_p} & config/{toml_p}",
                        guard.waypoints.len()
                    ),
                    Err(e) => format!("[Souvenir] Waypoint backup failed: {e}"),
                }
            } else {
                return;
            };
            let _ = host.chat_line(Text::literal(msg));
        }
        WpCommand::Restore => {
            let msg = if let Ok(mut guard) = state().lock() {
                ensure_config_loaded(&*host, &mut guard);
                match restore_waypoints_from_backup(&*host, &mut guard.waypoints) {
                    Ok(0) => "[Souvenir] All backed-up waypoints are already present.".to_owned(),
                    Ok(n) => format!("[Souvenir] Restored {n} waypoint(s) from backup!"),
                    Err(e) => format!("[Souvenir] Restore failed: {e}"),
                }
            } else {
                return;
            };
            let _ = host.chat_line(Text::literal(msg));
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let keys = [
            KeyRegistration::new(KEY_MENU, DEFAULT_KEY_MENU).label("key.souvenir.menu"),
            KeyRegistration::new(KEY_FREECAM, DEFAULT_KEY_FREECAM)
                .label("key.souvenir.freecam_toggle"),
            KeyRegistration::new(KEY_AUTOFISH, DEFAULT_KEY_AUTOFISH)
                .label("key.souvenir.autofish_toggle"),
            KeyRegistration::new(KEY_XRAY, DEFAULT_KEY_XRAY)
                .label("key.souvenir.xray_toggle"),
            KeyRegistration::new(KEY_BRIDGING, DEFAULT_KEY_BRIDGING)
                .label("key.souvenir.bridging_toggle"),
            KeyRegistration::new(KEY_GAMMA, DEFAULT_KEY_GAMMA)
                .label("key.souvenir.gamma_toggle"),
            KeyRegistration::new(KEY_NOFOG, DEFAULT_KEY_NOFOG)
                .label("key.souvenir.nofog_toggle"),
            KeyRegistration::new(KEY_ESP, DEFAULT_KEY_ESP).label("key.souvenir.esp_toggle"),
            KeyRegistration::new(KEY_ELYTRA, DEFAULT_KEY_ELYTRA)
                .label("key.souvenir.elytra_toggle"),
            KeyRegistration::new(KEY_NEWCHUNKS, DEFAULT_KEY_NEWCHUNKS)
                .label("key.souvenir.newchunks_toggle"),
            KeyRegistration::new(KEY_BOATFLY, DEFAULT_KEY_BOATFLY)
                .label("key.souvenir.boatfly_toggle"),
            KeyRegistration::new(KEY_TIMER, DEFAULT_KEY_TIMER)
                .label("key.souvenir.timer_toggle"),
            KeyRegistration::new(KEY_SCAFFOLD, DEFAULT_KEY_SCAFFOLD)
                .label("key.souvenir.scaffold_toggle"),
            KeyRegistration::new(KEY_BLOCK_ESP, DEFAULT_KEY_BLOCK_ESP)
                .label("key.souvenir.block_esp_toggle"),
            KeyRegistration::new(KEY_WAYPOINTS, DEFAULT_KEY_WAYPOINTS)
                .label("key.souvenir.waypoints_toggle"),
            KeyRegistration::new(KEY_WAYPOINT_ADD, DEFAULT_KEY_WAYPOINT_ADD)
                .label("key.souvenir.waypoint_add"),
            KeyRegistration::new(KEY_SAFE_MODE, DEFAULT_KEY_SAFE_MODE)
                .label("key.souvenir.safe_mode_toggle"),
            KeyRegistration::new(KEY_ZOOM, DEFAULT_KEY_ZOOM).label("key.souvenir.zoom"),
            KeyRegistration::new(KEY_AUTOCLICKER, DEFAULT_KEY_AUTOCLICKER)
                .label("key.souvenir.autoclicker_toggle"),
            KeyRegistration::new(KEY_MOB_ESP, DEFAULT_KEY_MOB_ESP)
                .label("key.souvenir.mob_esp_toggle"),
            KeyRegistration::new(KEY_CHUNK_BORDERS, DEFAULT_KEY_CHUNK_BORDERS)
                .label("key.souvenir.chunk_borders_toggle"),
        ];
        for key in keys {
            r.register_key_mapping(key);
        }

        // Register a single BlockPart sentinel so Horizon enables the BlockRenderVisibility
        // table pass; the lock-free `xray_visibility` mixin classifies 100% of registry states.
        let stone = r.block_key("minecraft:stone");
        r.block_part(stone, XrayPart);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        if !BRIDGING_ENABLED.load(Ordering::Relaxed) {
            return Flow::Continue;
        }
        let Some(result) = bridging::support::on_right_click(host, event.click) else {
            return Flow::Continue;
        };
        *event.cancellation_result = result;
        Flow::Cancel
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        let pressed = match event.action {
            KeyAction::Press => true,
            KeyAction::Release => false,
            _ => return,
        };
        if freecam::active()
            && let Some(input) = MOVES.iter().position(|m| *m == event.key)
            && (!pressed || host.playing())
        {
            freecam::hold(input, pressed);
        }
        if let Ok(mut guard) = state().lock()
            && guard.keybinds.matches_zoom_key(&event.key)
            && (!pressed || (host.playing() && host.mod_screen().is_none()))
        {
            let zoom_cfg = guard.cfg.zoom;
            guard.zoom_ctrl.on_key(pressed, zoom_cfg);
        }
    }

    fn compute_fov(&self, _: &dyn ClientHost, event: &mut ComputeFovEvent) {
        if let Ok(guard) = state().lock() {
            event.degrees = guard.zoom_ctrl.apply_fov(event.degrees, event.partial);
        }
    }

    fn player_turn(&self, _: &dyn ClientHost, event: &mut PlayerTurnEvent) -> Flow {
        let scale = zoom::turn_sensitivity_scale();
        if scale < 0.999 {
            event.xo *= f64::from(scale);
            event.yo *= f64::from(scale);
        }
        Flow::Continue
    }

    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        if event.held_repeat {
            return None;
        }
        let playing = host.playing()
            && !host.is_paused()
            && host.mod_screen().is_none()
            && !freecam::active();
        let ro: &dyn ClientHost = &*host;
        let cooldown = ro.local_attack_strength_scale(0.0).unwrap_or(1.0);
        let out = {
            let Ok(mut guard) = state().lock() else {
                return None;
            };
            let cfg = guard.cfg.autoclicker;
            let safe = guard.cfg.safe_mode;
            guard.autoclicker_ctrl.step(
                cfg,
                safe,
                playing,
                event.vanilla.attack_down,
                event.vanilla.use_down,
                cooldown,
            )
        };
        if out.attack_clicks == 0 && out.use_clicks == 0 {
            return None;
        }
        let mut next = event.vanilla;
        if out.attack_clicks > 0 {
            next.attack_clicks = next.attack_clicks.saturating_add(out.attack_clicks);
            next.miss_time = 0;
        }
        if out.use_clicks > 0 {
            next.use_clicks = next.use_clicks.saturating_add(out.use_clicks);
            next.right_click_delay = 0;
            next.use_delay = 0;
        }
        Some(next)
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let (cfg, use_mono) = state()
            .lock()
            .map(|g| (g.cfg.better_tooltips, g.cfg.smooth_mono_font))
            .unwrap_or_default();
        if !cfg.enabled {
            return;
        }
        let extra = build_better_tooltip_lines(host, event.stack, cfg);
        for spec in extra {
            let mut style = TextStyle::default();
            style.color = Some(spec.hex_color.to_owned());
            if use_mono {
                style.font = Some(GUI_MONO_FONT_ID.to_owned());
            }
            event
                .lines
                .push((Text::literal(spec.text).with_style(style), u32::MAX));
        }
    }

    fn render_tooltip_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipPreEvent<'_>,
    ) -> Flow {
        let Some(stack) = event.stack else {
            return Flow::Continue;
        };
        let (cfg, use_mono) = state()
            .lock()
            .map(|g| (g.cfg.shulker_view, g.cfg.smooth_mono_font))
            .unwrap_or_default();
        draw_shulker_preview(
            host,
            event.draw,
            stack,
            cfg,
            use_mono,
            *event.place,
            event.screen_width,
            event.screen_height,
        );
        Flow::Continue
    }

    fn movement_input(&self, host: &dyn ClientHost, event: &mut MovementInputEvent) {
        if freecam::active() {
            event.forward = 0.0;
            event.strafe = 0.0;
            event.jump = false;
            event.sneak = false;
            event.forward_key = false;
            event.backward_key = false;
            event.left_key = false;
            event.right_key = false;
            event.sprint = false;
            if let Ok(mut guard) = state().lock() {
                guard.boatfly_input = BoatFlyInput::default();
                guard.scaffold_jumping = false;
            }
            return;
        }

        let manual_move = event.forward_key
            || event.backward_key
            || event.left_key
            || event.right_key
            || event.jump
            || event.sneak;

        let (afk_strafe, scaffold_cfg) = if let Ok(mut guard) = state().lock() {
            if guard.cfg.safe_mode {
                guard.boatfly_input = BoatFlyInput::default();
                guard.scaffold_jumping = false;
                (AfkStrafe::None, ScaffoldSettings::default())
            } else {
                guard.boatfly_input = BoatFlyInput {
                    forward: event.forward_key,
                    backward: event.backward_key,
                    left: event.left_key,
                    right: event.right_key,
                    ascend: event.jump,
                    descend: event.sprint,
                };
                guard.scaffold_jumping = event.jump;
                if manual_move {
                    let interval = guard.cfg.autofish.afk_interval_secs;
                    guard.fish_afk.cancel_on_manual_input(interval);
                }
                (guard.fish_afk.current_strafe(), guard.cfg.scaffold)
            }
        } else {
            (AfkStrafe::None, ScaffoldSettings::default())
        };

        if !manual_move && afk_strafe != AfkStrafe::None {
            event.strafe = afk_strafe.strafe_value();
            event.left_key = afk_strafe == AfkStrafe::Left;
            event.right_key = afk_strafe == AfkStrafe::Right;
        }

        if scaffold_cfg.enabled
            && scaffold_cfg.safe_walk
            && !event.sneak
            && !event.jump
            && let Some(player) = host.local_player()
            && !player.is_spectator(host).unwrap_or(false)
            && let Some(level) = player.level(host)
            && let Some(feet) = player.entity().position(host)
            && let Some([yaw, _]) = player.entity().rotation(host)
        {
            let world = ClientBlockWorld { host, level };
            if should_safe_walk(&world, feet, yaw, event.forward, event.strafe) {
                event.sneak = true;
            }
        }
    }

    fn tick_target_millis(&self, _: &dyn ClientHost, event: &mut TickTargetMillisEvent) {
        let (in_world, mut timer_cfg) = state()
            .lock()
            .map(|g| {
                let mut t = g.cfg.timer;
                if g.cfg.safe_mode {
                    t.enabled = false;
                }
                (g.in_world, t)
            })
            .unwrap_or_default();
        if !in_world {
            timer_cfg.enabled = false;
        }
        event.millis = timer::target_millis(event.millis, timer_cfg, in_world);
    }

    fn entity_outline(&self, host: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
        let (esp, mob_esp, is_seen, cached_nick_color) = state()
            .lock()
            .map(|g| {
                let by_id = g
                    .player_nick_colors_by_id
                    .get(&event.entity_id)
                    .copied();
                (
                    g.cfg.esp,
                    g.cfg.mob_esp,
                    g.seen_players.contains(&event.entity_id),
                    by_id,
                )
            })
            .unwrap_or((EspSettings::default(), MobEspSettings::default(), false, None));
        let local_player = host.local_player();
        let is_local = local_player.is_some_and(|p| p.entity().id() == event.entity_id);
        let is_player = is_local || event.kind == PLAYER_KIND_ID || is_seen;

        if is_player {
            if !esp.enabled || !esp.show_outline {
                return;
            }
            if is_local && !esp.show_self {
                return;
            }
            let target_entity = if is_local {
                local_player.map(|p| p.entity())
            } else {
                host.entity(event.entity_id)
            };
            if !is_local
                && let Some(origin) = local_player.and_then(|p| p.entity().position(host))
                && let Some(target_pos) = target_entity.and_then(|e| e.position(host))
                && !within_range(origin, target_pos, esp.range)
            {
                return;
            }
            let sneaking = target_entity.and_then(|e| e.is_shift_key_down(host)) == Some(true);
            let nick_color = if esp.inherit_nick_color {
                cached_nick_color.or_else(|| {
                    let name = target_entity.and_then(|e| e.name(host))?;
                    let by_name = state().lock().ok().and_then(|g| {
                        g.player_nick_colors_by_name
                            .get(&name.to_ascii_lowercase())
                            .copied()
                    });
                    by_name.or_else(|| extract_legacy_color(&name, &name))
                })
            } else {
                None
            };
            *event.outline = Some(esp.rgb_for_player(sneaking, nick_color));
            return;
        }

        // Mob ESP glowing silhouette outline
        if mob_esp.enabled
            && mob_esp.show_outline
            && let Some(cat) = classify_entity_kind(event.kind)
            && mob_esp.includes(cat)
        {
            if let Some(origin) = local_player.and_then(|p| p.entity().position(host))
                && let Some(target_pos) = host
                    .entity(event.entity_id)
                    .and_then(|e| e.position(host))
                && !within_range(origin, target_pos, mob_esp.range)
            {
                return;
            }
            *event.outline = Some(mob_esp.color_for(cat));
        }
    }

    fn camera_pose(&self, _: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if let Some((at, yaw, pitch)) = freecam::view(event.partial) {
            *event.position = at;
            event.yaw = yaw;
            event.pitch = pitch;
        }
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        let steps = event.accumulated[1];
        if steps == 0 {
            return Flow::Continue;
        }
        match freecam::wheel(steps as f32) {
            Some(changed) => {
                if let Ok(mut guard) = state().lock() {
                    guard.cfg.freecam = changed;
                    save_config_to_disk(&*host, &guard.cfg);
                }
                Flow::Cancel
            }
            None => {
                if let Ok(mut guard) = state().lock() {
                    let zoom_cfg = guard.cfg.zoom;
                    if guard.zoom_ctrl.on_scroll(steps as f64, zoom_cfg) {
                        return Flow::Cancel;
                    }
                }
                Flow::Continue
            }
        }
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        if !event.starting {
            return;
        }
        let Some(kind) = classify_sound(&event.original.identifier) else {
            return;
        };
        if let Ok(mut guard) = state().lock()
            && guard.sounds.len() < MAX_QUEUED_SOUNDS
        {
            guard.sounds.push(SoundCue {
                kind,
                pos: event.original.position,
            });
        }
    }

    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if event.cancelled || event.key != InteractionKey::Use {
            return Flow::Continue;
        }

        // Client-side bridging assist (works on multiplayer servers without a server mod).
        if BRIDGING_ENABLED.load(Ordering::Relaxed)
            && matches!(
                event.attempt,
                InteractionAttempt::Press | InteractionAttempt::Held
            )
            && bridging::support::on_client_use(host)
        {
            return Flow::Cancel;
        }

        if event.attempt != InteractionAttempt::Press {
            return Flow::Continue;
        }

        let ro: &dyn ClientHost = &*host;
        let Some(player) = ro.local_player() else {
            return Flow::Continue;
        };
        if player.is_spectator(ro).unwrap_or(false) {
            return Flow::Continue;
        }
        if held_fishing_rod(ro, player).is_none() {
            return Flow::Continue;
        }
        let player_pos = player.entity().position(ro).unwrap_or([0.0; 3]);
        let bobbers = scan_bobbers(ro, player, player_pos);
        if let Ok(mut guard) = state().lock() {
            guard.fish.on_manual_use(true, &bobbers);
        }
        Flow::Continue
    }

    fn client_chat(&self, host: &mut dyn ClientHost, event: &mut ClientChatEvent<'_>) -> Flow {
        let Some(parsed) = parse_chat_command(event.message) else {
            return Flow::Continue;
        };
        match parsed {
            Ok(cmd) => handle_waypoint_chat_command(host, cmd),
            Err(err) => {
                let _ = host.chat_line(Text::literal(format!("[Souvenir] {err}")));
            }
        }
        Flow::Cancel
    }

    // --- Custom Config Panel Screen Hooks ---

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(ID) {
            return;
        }
        let _ = host.apply_screen_blur();
        let origin = current_player_pos(host);
        let Ok(mut guard) = state().lock() else {
            return;
        };
        ensure_config_loaded(host, &mut guard);
        sync_waypoint_world(host, &mut guard);
        let cfg_snapshot = guard.cfg.clone();
        let kb_snapshot = guard.keybinds.clone();
        let elytra_seed_status = guard.elytra_tracker.seed_status_label(cfg_snapshot.elytra);
        let newchunks_counts = guard.newchunks_tracker.counts();
        let block_esp_count = guard
            .block_esp_tracker
            .tracked_count(cfg_snapshot.block_esp);
        let wp_entries = guard
            .waypoints
            .panel_entries(cfg_snapshot.waypoints, origin);
        let wp_world_label = format!(
            "{} ({})",
            guard.waypoints.current_world(),
            Waypoint::dim_display_name(guard.waypoints.current_dimension())
        );
        let wp_total = guard.waypoints.len();
        let ctx = PanelContext {
            freecam_active: freecam::active(),
            keybinds: &kb_snapshot,
            elytra_seed_status,
            newchunks_counts,
            block_esp_count,
            waypoints: &wp_entries,
            waypoint_world_label: &wp_world_label,
            waypoint_total_count: wp_total,
        };
        let mut canvas = DrawContextCanvas {
            host,
            draw: event.draw,
            use_mono: cfg_snapshot.smooth_mono_font,
        };
        guard
            .panel
            .render(&mut canvas, event.screen.mouse, &cfg_snapshot, ctx);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let origin = current_player_pos(host);
        let Ok(mut guard) = state().lock() else {
            return Flow::Cancel;
        };
        ensure_config_loaded(host, &mut guard);
        sync_waypoint_world(host, &mut guard);
        let mut cfg = guard.cfg.clone();
        let kb_snapshot = guard.keybinds.clone();
        let elytra_seed_status = guard.elytra_tracker.seed_status_label(cfg.elytra);
        let newchunks_counts = guard.newchunks_tracker.counts();
        let block_esp_count = guard.block_esp_tracker.tracked_count(cfg.block_esp);
        let wp_entries = guard.waypoints.panel_entries(cfg.waypoints, origin);
        let wp_world_label = format!(
            "{} ({})",
            guard.waypoints.current_world(),
            Waypoint::dim_display_name(guard.waypoints.current_dimension())
        );
        let wp_total = guard.waypoints.len();
        let ctx = PanelContext {
            freecam_active: freecam::active(),
            keybinds: &kb_snapshot,
            elytra_seed_status,
            newchunks_counts,
            block_esp_count,
            waypoints: &wp_entries,
            waypoint_world_label: &wp_world_label,
            waypoint_total_count: wp_total,
        };
        let action = guard
            .panel
            .mouse_pressed(event.screen.mouse, event.button, &mut cfg, ctx);
        guard.cfg = cfg;
        apply_panel_action(host, action, &mut guard);
        if action.consumed {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let origin = current_player_pos(host);
        let Ok(mut guard) = state().lock() else {
            return Flow::Cancel;
        };
        let mut cfg = guard.cfg.clone();
        let kb_snapshot = guard.keybinds.clone();
        let elytra_seed_status = guard.elytra_tracker.seed_status_label(cfg.elytra);
        let newchunks_counts = guard.newchunks_tracker.counts();
        let block_esp_count = guard.block_esp_tracker.tracked_count(cfg.block_esp);
        let wp_entries = guard.waypoints.panel_entries(cfg.waypoints, origin);
        let wp_world_label = format!(
            "{} ({})",
            guard.waypoints.current_world(),
            Waypoint::dim_display_name(guard.waypoints.current_dimension())
        );
        let wp_total = guard.waypoints.len();
        let ctx = PanelContext {
            freecam_active: freecam::active(),
            keybinds: &kb_snapshot,
            elytra_seed_status,
            newchunks_counts,
            block_esp_count,
            waypoints: &wp_entries,
            waypoint_world_label: &wp_world_label,
            waypoint_total_count: wp_total,
        };
        let action = guard.panel.mouse_dragged(event.screen.mouse, &mut cfg, ctx);
        guard.cfg = cfg;
        apply_panel_action(host, action, &mut guard);
        Flow::Cancel
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        _: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if let Ok(mut guard) = state().lock() {
            let _ = guard.panel.mouse_released();
        }
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let origin = current_player_pos(host);
        if let Ok(mut guard) = state().lock() {
            let cfg_snapshot = guard.cfg.clone();
            let kb_snapshot = guard.keybinds.clone();
            let elytra_seed_status = guard.elytra_tracker.seed_status_label(cfg_snapshot.elytra);
            let newchunks_counts = guard.newchunks_tracker.counts();
            let block_esp_count = guard
                .block_esp_tracker
                .tracked_count(cfg_snapshot.block_esp);
            let wp_entries = guard
                .waypoints
                .panel_entries(cfg_snapshot.waypoints, origin);
            let wp_world_label = format!(
                "{} ({})",
                guard.waypoints.current_world(),
                Waypoint::dim_display_name(guard.waypoints.current_dimension())
            );
            let wp_total = guard.waypoints.len();
            let ctx = PanelContext {
                freecam_active: freecam::active(),
                keybinds: &kb_snapshot,
                elytra_seed_status,
                newchunks_counts,
                block_esp_count,
                waypoints: &wp_entries,
                waypoint_world_label: &wp_world_label,
                waypoint_total_count: wp_total,
            };
            let _ =
                guard
                    .panel
                    .mouse_scrolled(event.screen.mouse, event.scroll[1], &cfg_snapshot, ctx);
        }
        Flow::Cancel
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if let Ok(mut guard) = state().lock()
            && guard.panel.char_typed(event.c)
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        if let Ok(mut guard) = state().lock() {
            if guard.panel.is_text_focused() || (event.key == "key.keyboard.escape" && guard.panel.has_open_settings()) {
                let action = guard.panel.key_pressed(&event.key);
                apply_panel_action(host, action, &mut guard);
                return Flow::Cancel;
            }
            if !event.repeat && guard.keybinds.matches_menu_key(&event.key) {
                guard.close_panel_requested = true;
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn screen_closing(&self, host: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        if host.mod_screen() == Some(ID)
            && let Ok(mut guard) = state().lock()
        {
            guard.panel.on_close();
            guard.close_panel_requested = false;
        }
    }

    // --- Render Hooks (NoFog, Player ESP, Elytra Finder ESP & HUD, NewChunks) ---

    fn render_fog(&self, _: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        let nofog = state()
            .lock()
            .map(|g| g.cfg.nofog)
            .unwrap_or_default();
        if nofog.clears(map_fog_kind(event.fog_type)) {
            event.fog.environmental_start = NOFOG_START;
            event.fog.environmental_end = NOFOG_END;
            event.fog.render_distance_start = NOFOG_START;
            event.fog.render_distance_end = NOFOG_END;
            event.fog.sky_end = NOFOG_END;
            event.fog.cloud_end = NOFOG_END;
        }
    }

    fn render_player_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        if !event.who.local
            && let Ok(mut guard) = state().lock()
        {
            guard.seen_players.insert(event.player.id);
        }
        Flow::Continue
    }

    fn render_name_tag(&self, _: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        let (esp, is_seen) = state()
            .lock()
            .map(|g| (g.cfg.esp, g.seen_players.contains(&event.entity_id)))
            .unwrap_or_default();
        if esp.enabled && esp.force_nametags && (event.kind == PLAYER_KIND_ID || is_seen) {
            event.visible = true;
        }
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterLevel {
            return;
        }
        let cam_pos = event.view.camera;
        let player_pos = host
            .local_player()
            .and_then(|p| p.entity().position(host))
            .unwrap_or(cam_pos);
        let player_y = player_pos[1];

        let (
            esp,
            mob_esp,
            chunk_borders,
            seen_players,
            elytra_cfg,
            elytra_targets,
            nc_cfg,
            nc_targets,
            block_esp_cfg,
            block_esp_targets,
            wp_cfg,
            wp_targets,
        ) = match state().lock() {
            Ok(g) => {
                let e_targets = if g.cfg.elytra.enabled {
                    g.elytra_tracker.visible_targets(
                        g.cfg.elytra,
                        cam_pos,
                        ELYTRA_WORLD_MAX_PREDICTED,
                    )
                } else {
                    Vec::new()
                };
                let n_targets = if g.cfg.newchunks.enabled {
                    g.newchunks_tracker
                        .visible_chunks(g.cfg.newchunks, cam_pos)
                } else {
                    Vec::new()
                };
                let b_targets = if g.cfg.block_esp.enabled {
                    g.block_esp_tracker.visible_targets(
                        g.cfg.block_esp,
                        cam_pos,
                        BLOCK_ESP_MAX_RENDER_TARGETS,
                    )
                } else {
                    Vec::new()
                };
                let w_targets = if g.cfg.waypoints.enabled {
                    g.waypoints.visible_for_render(g.cfg.waypoints, cam_pos)
                } else {
                    Vec::new()
                };
                (
                    g.cfg.esp,
                    g.cfg.mob_esp,
                    g.cfg.chunk_borders,
                    g.seen_players.clone(),
                    g.cfg.elytra,
                    e_targets,
                    g.cfg.newchunks,
                    n_targets,
                    g.cfg.block_esp,
                    b_targets,
                    g.cfg.waypoints,
                    w_targets,
                )
            }
            Err(_) => (
                EspSettings::default(),
                MobEspSettings::default(),
                ChunkBordersSettings::default(),
                HashSet::new(),
                ElytraSettings::default(),
                Vec::new(),
                NewChunksSettings::default(),
                Vec::new(),
                BlockEspSettings::default(),
                Vec::new(),
                WaypointSettings::default(),
                Vec::new(),
            ),
        };
        draw_chunk_borders(event, chunk_borders, player_pos);
        draw_newchunks(event, nc_cfg, player_y, &nc_targets);
        draw_block_esp(host, event, block_esp_cfg, &block_esp_targets);
        draw_mob_esp(host, event, mob_esp);
        draw_player_esp(host, event, esp, &seen_players);
        draw_elytra_esp(host, event, elytra_cfg, &elytra_targets);
        draw_waypoints_world(host, event, wp_cfg, &wp_targets);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if event.gui_hidden || !host.playing() || host.mod_screen().is_some() {
            return;
        }
        let Some(camera) = host.camera() else {
            return;
        };
        let origin = host
            .local_player()
            .and_then(|p| p.entity().position(host))
            .unwrap_or(camera.position);

        let (elytra_snapshot, wp_snapshot) = match state().lock() {
            Ok(g) => {
                let cfg = g.cfg.elytra;
                let e_snap = if !cfg.enabled
                    || !cfg.show_hud
                    || !g.elytra_tracker.active_for_dimension(cfg)
                {
                    None
                } else {
                    let counts = g.elytra_tracker.counts();
                    let has_seed = g.elytra_tracker.effective_seed(cfg).is_some();
                    let targets = g
                        .elytra_tracker
                        .visible_targets(cfg, origin, ELYTRA_HUD_MAX_ROWS);
                    Some((cfg, counts, has_seed, targets))
                };
                let w_cfg = g.cfg.waypoints;
                let w_snap = if w_cfg.enabled && w_cfg.show_labels {
                    let list = g.waypoints.visible_for_render(w_cfg, camera.position);
                    if list.is_empty() {
                        None
                    } else {
                        Some((w_cfg, list))
                    }
                } else {
                    None
                };
                (e_snap, w_snap)
            }
            Err(_) => (None, None),
        };

        if let Some((w_cfg, w_list)) = wp_snapshot {
            draw_waypoints_labels(host, event.batch, w_cfg, camera.position, &w_list);
        }

        if let Some((cfg, counts, has_seed, targets)) = elytra_snapshot {
            draw_elytra_hud(
                event.batch,
                cfg,
                counts,
                has_seed,
                origin,
                camera.yaw,
                &targets,
            );
        }
    }

    // --- Client Tick ---

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        // 0. Ensure config loaded from <game_folder>/config/souvenir.toml & tick panel status.
        let (mut close_req, mut fc_toggle_req, mut cfg) = {
            let Ok(mut guard) = state().lock() else {
                return;
            };
            ensure_config_loaded(&*host, &mut guard);
            guard.panel.tick();
            if guard.keybind_sync_cooldown == 0 {
                guard.keybind_sync_cooldown = KEYBIND_SYNC_INTERVAL_TICKS;
                KEYBIND_SYNC_DUE.store(true, Ordering::Release);
            } else {
                guard.keybind_sync_cooldown -= 1;
            }
            let close = std::mem::take(&mut guard.close_panel_requested);
            let fc = std::mem::take(&mut guard.toggle_freecam_requested);
            (close, fc, guard.cfg.clone())
        };

        // Handle Config Panel open/close
        while host.consume_click(ID, KEY_MENU) {
            if host.mod_screen() == Some(ID) {
                close_req = true;
            } else if host.mod_screen_open(ID) {
                KEYBIND_SYNC_DUE.store(true, Ordering::Release);
                if let Ok(mut guard) = state().lock() {
                    guard.panel.on_open();
                }
            }
        }
        if close_req {
            host.mod_screen_close(ID);
            if let Ok(mut guard) = state().lock() {
                guard.panel.on_close();
            }
        }

        // 1. Handle module toggle hotkeys
        let mut cfg_dirty = false;
        let chat_feedback = cfg.chat_feedback;

        while host.consume_click(ID, KEY_SAFE_MODE) {
            cfg.safe_mode = !cfg.safe_mode;
            cfg.enforce_safe_mode();
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.safe_mode {
                    "[Souvenir] Safe Mode: ON (render tweaks only — non-render modules disabled)"
                } else {
                    "[Souvenir] Safe Mode: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_FREECAM) {
            fc_toggle_req = true;
        }
        if fc_toggle_req {
            if freecam::active() {
                exit_freecam(host);
                notify(host, chat_feedback, "[Souvenir] Freecam: OFF");
            } else {
                enter_freecam(host, cfg.freecam);
                if freecam::active() {
                    notify(host, chat_feedback, "[Souvenir] Freecam: ON");
                }
            }
        }

        while host.consume_click(ID, KEY_AUTOFISH) {
            if cfg.safe_mode {
                notify(
                    host,
                    chat_feedback,
                    "[Souvenir] AutoFish blocked by Safe Mode (render tweaks only)",
                );
            } else {
                cfg.autofish.enabled = !cfg.autofish.enabled;
                cfg_dirty = true;
                notify(
                    host,
                    chat_feedback,
                    if cfg.autofish.enabled {
                        "[Souvenir] AutoFish: ON"
                    } else {
                        "[Souvenir] AutoFish: OFF"
                    },
                );
            }
        }

        while host.consume_click(ID, KEY_XRAY) {
            cfg.xray.enabled = !cfg.xray.enabled;
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.xray.enabled {
                    "[Souvenir] X-Ray: ON"
                } else {
                    "[Souvenir] X-Ray: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_BRIDGING) {
            if cfg.safe_mode {
                notify(
                    host,
                    chat_feedback,
                    "[Souvenir] Bridging blocked by Safe Mode (render tweaks only)",
                );
            } else {
                cfg.bridging_enabled = !cfg.bridging_enabled;
                cfg_dirty = true;
                notify(
                    host,
                    chat_feedback,
                    if cfg.bridging_enabled {
                        "[Souvenir] Bridging: ON"
                    } else {
                        "[Souvenir] Bridging: OFF"
                    },
                );
            }
        }

        while host.consume_click(ID, KEY_GAMMA) {
            cfg.gamma.enabled = !cfg.gamma.enabled;
            cfg_dirty = true;
            let msg = if cfg.gamma.enabled {
                if cfg.gamma.fullbright {
                    "[Souvenir] Gamma: ON (Fullbright)".to_owned()
                } else {
                    format!("[Souvenir] Gamma: ON ({:.1}x)", cfg.gamma.level)
                }
            } else {
                "[Souvenir] Gamma: OFF".to_owned()
            };
            notify(host, chat_feedback, &msg);
        }

        while host.consume_click(ID, KEY_NOFOG) {
            cfg.nofog.enabled = !cfg.nofog.enabled;
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.nofog.enabled {
                    "[Souvenir] NoFog: ON"
                } else {
                    "[Souvenir] NoFog: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_ESP) {
            cfg.esp.enabled = !cfg.esp.enabled;
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.esp.enabled {
                    "[Souvenir] Player ESP: ON"
                } else {
                    "[Souvenir] Player ESP: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_ELYTRA) {
            cfg.elytra.enabled = !cfg.elytra.enabled;
            cfg_dirty = true;
            if cfg.elytra.enabled {
                ELYTRA_SCAN_DUE.store(true, Ordering::Release);
            }
            notify(
                host,
                chat_feedback,
                if cfg.elytra.enabled {
                    "[Souvenir] Elytra Finder: ON"
                } else {
                    "[Souvenir] Elytra Finder: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_NEWCHUNKS) {
            cfg.newchunks.enabled = !cfg.newchunks.enabled;
            cfg_dirty = true;
            if cfg.newchunks.enabled {
                NEWCHUNKS_SCAN_DUE.store(true, Ordering::Release);
            }
            notify(
                host,
                chat_feedback,
                if cfg.newchunks.enabled {
                    "[Souvenir] NewChunks: ON"
                } else {
                    "[Souvenir] NewChunks: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_BOATFLY) {
            if cfg.safe_mode {
                notify(
                    host,
                    chat_feedback,
                    "[Souvenir] Boat Fly blocked by Safe Mode (render tweaks only)",
                );
            } else {
                cfg.boatfly.enabled = !cfg.boatfly.enabled;
                cfg_dirty = true;
                notify(
                    host,
                    chat_feedback,
                    if cfg.boatfly.enabled {
                        "[Souvenir] Boat Fly: ON"
                    } else {
                        "[Souvenir] Boat Fly: OFF"
                    },
                );
            }
        }

        while host.consume_click(ID, KEY_TIMER) {
            if cfg.safe_mode {
                notify(
                    host,
                    chat_feedback,
                    "[Souvenir] Timer blocked by Safe Mode (render tweaks only)",
                );
            } else {
                cfg.timer.enabled = !cfg.timer.enabled;
                cfg_dirty = true;
                let msg = if cfg.timer.enabled {
                    format!("[Souvenir] Timer: ON ({:.2}x)", cfg.timer.speed)
                } else {
                    "[Souvenir] Timer: OFF".to_owned()
                };
                notify(host, chat_feedback, &msg);
            }
        }

        while host.consume_click(ID, KEY_SCAFFOLD) {
            if cfg.safe_mode {
                notify(
                    host,
                    chat_feedback,
                    "[Souvenir] Scaffold blocked by Safe Mode (render tweaks only)",
                );
            } else {
                cfg.scaffold.enabled = !cfg.scaffold.enabled;
                cfg_dirty = true;
                notify(
                    host,
                    chat_feedback,
                    if cfg.scaffold.enabled {
                        "[Souvenir] Scaffold: ON"
                    } else {
                        "[Souvenir] Scaffold: OFF"
                    },
                );
            }
        }

        while host.consume_click(ID, KEY_BLOCK_ESP) {
            cfg.block_esp.enabled = !cfg.block_esp.enabled;
            cfg_dirty = true;
            if cfg.block_esp.enabled {
                BLOCK_ESP_SCAN_DUE.store(true, Ordering::Release);
            }
            notify(
                host,
                chat_feedback,
                if cfg.block_esp.enabled {
                    "[Souvenir] Block ESP: ON"
                } else {
                    "[Souvenir] Block ESP: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_WAYPOINTS) {
            cfg.waypoints.enabled = !cfg.waypoints.enabled;
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.waypoints.enabled {
                    "[Souvenir] Waypoints: ON"
                } else {
                    "[Souvenir] Waypoints: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_AUTOCLICKER) {
            if cfg.safe_mode {
                notify(
                    host,
                    chat_feedback,
                    "[Souvenir] AutoClicker blocked by Safe Mode (render tweaks only)",
                );
            } else {
                cfg.autoclicker.enabled = !cfg.autoclicker.enabled;
                cfg_dirty = true;
                notify(
                    host,
                    chat_feedback,
                    if cfg.autoclicker.enabled {
                        "[Souvenir] AutoClicker: ON"
                    } else {
                        "[Souvenir] AutoClicker: OFF"
                    },
                );
            }
        }

        while host.consume_click(ID, KEY_MOB_ESP) {
            cfg.mob_esp.enabled = !cfg.mob_esp.enabled;
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.mob_esp.enabled {
                    "[Souvenir] Mob ESP: ON"
                } else {
                    "[Souvenir] Mob ESP: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_CHUNK_BORDERS) {
            cfg.chunk_borders.enabled = !cfg.chunk_borders.enabled;
            cfg_dirty = true;
            notify(
                host,
                chat_feedback,
                if cfg.chunk_borders.enabled {
                    "[Souvenir] Chunk Borders: ON"
                } else {
                    "[Souvenir] Chunk Borders: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_WAYPOINT_ADD) {
            if let Some(pos) = current_player_block_pos(&*host)
                && let Ok(mut guard) = state().lock()
            {
                sync_waypoint_world(&*host, &mut guard);
                let wp = guard
                    .waypoints
                    .add(None, pos, cfg.waypoints.default_color, unix_now_secs());
                save_waypoints_and_coords(&*host, &guard.waypoints, true);
                let msg = format!(
                    "[Souvenir] Waypoint '{}' saved at {}, {}, {} [{}]",
                    wp.name,
                    wp.x,
                    wp.y,
                    wp.z,
                    Waypoint::dim_short_tag(&wp.dimension)
                );
                drop(guard);
                notify(host, chat_feedback, &msg);
            }
        }

        // 2. Persist hotkey changes, refresh X-Ray visibility, & drive Elytra + NewChunks scans
        if cfg_dirty {
            sync_atomics(&cfg);
            save_config_to_disk(&*host, &cfg);
        }

        let player_opt = host.local_player();
        let in_world = player_opt.is_some();
        let living_state = player_opt.map(|p| {
            let ro: &dyn ClientHost = &*host;
            let alive = ro
                .living(p.entity())
                .map(|liv| {
                    liv.alive(ro).unwrap_or(true) && liv.health(ro).map(|h| h > 0.0).unwrap_or(true)
                })
                .unwrap_or(true);
            let bpos = p.entity().position(ro).map(|pos| {
                [
                    pos[0].floor() as i32,
                    pos[1].floor() as i32,
                    pos[2].floor() as i32,
                ]
            });
            (alive, bpos)
        });
        let (needs_xray_refresh, elytra_alerts, elytra_chat_alerts, death_wp_msg) =
            if let Ok(mut guard) = state().lock() {
                if cfg_dirty {
                    guard.cfg = cfg.clone();
                    enforce_safe_mode_runtime(&mut guard);
                }
                let was_in_world = guard.in_world;
                guard.in_world = in_world;
                if in_world && !was_in_world {
                    sync_waypoint_world(&*host, &mut guard);
                }

                // Auto Death Waypoint detection on alive -> dead transition.
                let mut death_msg = None;
                if let Some((alive, bpos)) = living_state {
                    if alive {
                        guard.player_was_alive = true;
                        if let Some(p) = bpos {
                            guard.last_alive_pos = Some(p);
                        }
                    } else if guard.player_was_alive {
                        guard.player_was_alive = false;
                        if guard.cfg.waypoints.auto_death
                            && let Some(pos) = bpos.or(guard.last_alive_pos)
                        {
                            sync_waypoint_world(&*host, &mut guard);
                            let wp = guard.waypoints.add_death(pos, unix_now_secs());
                            save_waypoints_and_coords(&*host, &guard.waypoints, true);
                            death_msg = Some(format!(
                                "[Souvenir] Death waypoint saved at {}, {}, {} [{}]",
                                wp.x,
                                wp.y,
                                wp.z,
                                Waypoint::dim_short_tag(&wp.dimension)
                            ));
                        }
                    }
                } else {
                    guard.player_was_alive = false;
                    guard.last_alive_pos = None;
                }

                let current_xray = guard.cfg.xray;
                let prev_applied = guard.applied_xray;

                let refresh = if !in_world {
                    false
                } else if !was_in_world {
                    current_xray.enabled
                } else {
                    prev_applied.visibility_changed(current_xray)
                };
                if in_world {
                    guard.applied_xray = current_xray;
                }

                // Refresh cached player nickname/team colors for O(1) outline coloring.
                if in_world && guard.cfg.esp.enabled && guard.cfg.esp.inherit_nick_color {
                    if guard.nick_color_sync_cooldown == 0 {
                        guard.nick_color_sync_cooldown = 5;
                        let mut by_id = std::mem::take(&mut guard.player_nick_colors_by_id);
                        let mut by_name = std::mem::take(&mut guard.player_nick_colors_by_name);
                        refresh_player_nick_colors(&*host, &mut by_id, &mut by_name);
                        guard.player_nick_colors_by_id = by_id;
                        guard.player_nick_colors_by_name = by_name;
                    } else {
                        guard.nick_color_sync_cooldown -= 1;
                    }
                } else {
                    guard.nick_color_sync_cooldown = 0;
                }

                // Schedule Elytra chunk/entity scans every 5 ticks while in world and enabled.
                if in_world && guard.cfg.elytra.enabled {
                    if guard.elytra_scan_cooldown == 0 {
                        guard.elytra_scan_cooldown = ELYTRA_SCAN_INTERVAL_TICKS;
                        ELYTRA_SCAN_DUE.store(true, Ordering::Release);
                    } else {
                        guard.elytra_scan_cooldown -= 1;
                    }
                } else {
                    guard.elytra_scan_cooldown = 0;
                    ELYTRA_SCAN_DUE.store(false, Ordering::Relaxed);
                }

                // Schedule NewChunks initial-chunk palette scans every 5 ticks while enabled.
                if in_world && guard.cfg.newchunks.enabled {
                    if guard.newchunks_scan_cooldown == 0 {
                        guard.newchunks_scan_cooldown = NEWCHUNKS_SCAN_INTERVAL_TICKS;
                        NEWCHUNKS_SCAN_DUE.store(true, Ordering::Release);
                    } else {
                        guard.newchunks_scan_cooldown -= 1;
                    }
                } else {
                    guard.newchunks_scan_cooldown = 0;
                    NEWCHUNKS_SCAN_DUE.store(false, Ordering::Relaxed);
                }

                // Schedule Block ESP incremental chunk scans every 5 ticks while enabled.
                if in_world && guard.cfg.block_esp.enabled {
                    if guard.block_esp_scan_cooldown == 0 {
                        guard.block_esp_scan_cooldown = BLOCK_ESP_SCAN_INTERVAL_TICKS;
                        BLOCK_ESP_SCAN_DUE.store(true, Ordering::Release);
                    } else {
                        guard.block_esp_scan_cooldown -= 1;
                    }
                } else {
                    guard.block_esp_scan_cooldown = 0;
                    BLOCK_ESP_SCAN_DUE.store(false, Ordering::Relaxed);
                }

                let alerts = guard.elytra_tracker.take_alerts();
                (refresh, alerts, guard.cfg.elytra.chat_alerts, death_msg)
            } else {
                (false, Vec::new(), false, None)
            };

        if let Some(msg) = death_wp_msg {
            notify(host, chat_feedback, &msg);
        }

        if needs_xray_refresh {
            host.refresh_render_visibility();
        }

        if elytra_chat_alerts && !elytra_alerts.is_empty() {
            let origin = host
                .local_player()
                .and_then(|p| p.entity().position(host))
                .unwrap_or([0.0; 3]);
            for alert in elytra_alerts {
                let dx = f64::from(alert.pos[0]) + 0.5 - origin[0];
                let dz = f64::from(alert.pos[2]) + 0.5 - origin[2];
                let dist = dx.hypot(dz).round() as i32;
                let dir = cardinal_dir(dx, dz);
                let _ = host.chat_line(Text::literal(format!(
                    "[Souvenir] {} found at X={} Y={} Z={} ({dist}m {dir})",
                    alert.kind.alert_label(),
                    alert.pos[0],
                    alert.pos[1],
                    alert.pos[2],
                )));
            }
        }

        // 3. Drive Zoom & Freecam tick
        let playing_now = host.playing() && host.mod_screen().is_none();
        if let Ok(mut guard) = state().lock() {
            let zoom_cfg = guard.cfg.zoom;
            guard.zoom_ctrl.tick(zoom_cfg, playing_now);
        }
        if freecam::active() {
            if host.camera_entity().is_none() {
                exit_freecam(host);
            } else {
                host.set_camera_type(CameraType::ThirdPersonBack);
                let fc = cfg.freecam;
                freecam::set_settings(fc);
                let ro: &dyn ClientHost = &*host;
                freecam::tick(|block| !fc.noclip && !ro.block_collision(block).is_empty());
            }
        }

        // 3b. Drive Scaffold tick
        let (scaffold_cfg, safe_mode, scaffold_jumping) = state()
            .lock()
            .map(|g| (g.cfg.scaffold, g.cfg.safe_mode, g.scaffold_jumping))
            .unwrap_or((ScaffoldSettings::default(), false, false));
        tick_scaffold(host, scaffold_cfg, safe_mode, scaffold_jumping);

        // 4. Drive AutoFish tick
        if host.is_paused() {
            return;
        }
        let ro: &dyn ClientHost = &*host;
        let Some(player) = ro.local_player() else {
            if let Ok(mut guard) = state().lock() {
                guard.fish.reset();
                let interval = guard.cfg.autofish.afk_interval_secs;
                guard.fish_afk.reset(interval);
                guard.sounds.clear();
            }
            return;
        };
        if player.is_spectator(ro).unwrap_or(false) {
            if let Ok(mut guard) = state().lock() {
                guard.fish.reset();
                let interval = guard.cfg.autofish.afk_interval_secs;
                guard.fish_afk.reset(interval);
                guard.sounds.clear();
            }
            return;
        }

        let rod = held_fishing_rod(ro, player);
        let player_pos = player.entity().position(ro).unwrap_or([0.0; 3]);
        let playing = ro.playing();
        let bobbers = if rod.is_some() {
            scan_bobbers(ro, player, player_pos)
        } else {
            Vec::new()
        };

        let action = if let Ok(mut guard) = state().lock() {
            if guard.cfg.safe_mode {
                guard.fish.reset();
                let interval = guard.cfg.autofish.afk_interval_secs;
                guard.fish_afk.reset(interval);
                guard.sounds.clear();
                FishAction::None
            } else {
                let sounds = std::mem::take(&mut guard.sounds);
                let mut fish_settings = guard.cfg.autofish;
                fish_settings.chat_feedback = guard.cfg.chat_feedback;
                let act = guard.fish.tick(
                    fish_settings,
                    FishTickInput {
                        playing,
                        player_pos,
                        rod,
                        bobbers: &bobbers,
                        sounds: &sounds,
                    },
                );
                let afk_active = playing
                    && !freecam::active()
                    && rod.is_some()
                    && guard.fish.is_active_fishing();
                let _ = guard.fish_afk.tick(afk_active, fish_settings);
                act
            }
        } else {
            FishAction::None
        };

        match action {
            FishAction::None => {}
            FishAction::UseRod => {
                let _ = host.click_mapping("key.use");
            }
            FishAction::UseRodAndWarnLowDurability(rem) => {
                let _ = host.click_mapping("key.use");
                notify(
                    host,
                    chat_feedback,
                    &format!(
                        "[Souvenir] AutoFish stopped recasting: rod durability low ({rem} left)."
                    ),
                );
            }
            FishAction::WarnLowDurability(rem) => {
                notify(
                    host,
                    chat_feedback,
                    &format!(
                        "[Souvenir] AutoFish stopped recasting: rod durability low ({rem} left)."
                    ),
                );
            }
        }
    }

    fn client_disconnecting(&self, _: &dyn ClientHost, _: &mut ClientDisconnectingEvent) {
        reset_world_state();
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        reset_world_state();
    }
}

#[cfg(test)]
mod sharp_outline_tests {
    use super::*;

    #[test]
    fn sharp_outline_radius_scales_cleanly_from_line_width() {
        assert_eq!(sharp_outline_radius_from_width(0.5), 1);
        assert_eq!(sharp_outline_radius_from_width(1.0), 1);
        assert_eq!(sharp_outline_radius_from_width(1.5), 1);
        assert_eq!(sharp_outline_radius_from_width(2.0), 2);
        assert_eq!(sharp_outline_radius_from_width(3.0), 2);
        assert_eq!(sharp_outline_radius_from_width(3.5), 3);
        assert_eq!(sharp_outline_radius_from_width(5.0), 4);
        assert_eq!(sharp_outline_radius_from_width(f32::NAN), 1);
    }

    #[test]
    fn sharp_outline_buffer_packs_quads_with_exact_configured_rgb() {
        clear_sharp_outline_vertices();
        let quad = [
            ([1.0, 2.0, 3.0], [0.0, 0.0]),
            ([4.0, 5.0, 6.0], [1.0, 0.0]),
            ([7.0, 8.0, 9.0], [1.0, 1.0]),
            ([10.0, 11.0, 12.0], [0.0, 1.0]),
        ];
        push_sharp_outline_quads(quad, 0x0012_3456);
        let (bytes, quads) = take_sharp_outline_bytes();
        assert_eq!(quads, 1);
        assert_eq!(bytes.len(), 96);
        // First vertex RGBA sits at bytes 20..24: exact 0x12, 0x34, 0x56, 0xFF
        assert_eq!(&bytes[20..24], &[0x12, 0x34, 0x56, 0xFF]);
        // Subsequent take is empty
        let (empty, zero) = take_sharp_outline_bytes();
        assert_eq!(zero, 0);
        assert!(empty.is_empty());
    }
}
