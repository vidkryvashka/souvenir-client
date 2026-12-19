//! Persistent configuration for Souvenir, stored as `config/souvenir.toml`
//! inside the Horizon game folder via `ConfigHost::config_files`.

use crate::autoclicker::AutoClickerSettings;
use crate::autofish;
use crate::block_esp::BlockEspSettings;
use crate::boatfly::BoatFlySettings;
use crate::chunk_borders::ChunkBordersSettings;
use crate::elytra::{ElytraSettings, parse_seed_str};
use crate::freecam;
use crate::mob_esp::MobEspSettings;
use crate::newchunks::NewChunksSettings;
use crate::render::{EspSettings, GammaSettings, NoFogSettings};
use crate::scaffold::ScaffoldSettings;
use crate::timer::TimerSettings;
use crate::tooltips::{BetterTooltipsSettings, ShulkerViewSettings};
use crate::waypoints::WaypointSettings;
use crate::xray;
use crate::zoom::ZoomSettings;

/// Relative path inside the game's `config/` directory (`<game_folder>/config/souvenir.toml`).
pub const CONFIG_FILE_NAME: &str = "souvenir.toml";
/// Legacy config filename migrated automatically when `config/souvenir.toml` does not exist yet.
pub const LEGACY_CONFIG_FILE_NAME: &str = "horizon_suite.toml";

#[derive(Clone, Debug, PartialEq)]
pub struct SuiteConfig {
    pub chat_feedback: bool,
    pub safe_mode: bool,
    pub smooth_mono_font: bool,
    pub freecam: freecam::Settings,
    pub zoom: ZoomSettings,
    pub autofish: autofish::Settings,
    pub autoclicker: AutoClickerSettings,
    pub xray: xray::Settings,
    pub bridging_enabled: bool,
    pub gamma: GammaSettings,
    pub nofog: NoFogSettings,
    pub esp: EspSettings,
    pub mob_esp: MobEspSettings,
    pub block_esp: BlockEspSettings,
    pub chunk_borders: ChunkBordersSettings,
    pub shulker_view: ShulkerViewSettings,
    pub better_tooltips: BetterTooltipsSettings,
    pub waypoints: WaypointSettings,
    pub elytra: ElytraSettings,
    pub newchunks: NewChunksSettings,
    pub boatfly: BoatFlySettings,
    pub timer: TimerSettings,
    pub scaffold: ScaffoldSettings,
}

impl Default for SuiteConfig {
    fn default() -> Self {
        let mut cfg = Self {
            chat_feedback: true,
            safe_mode: true,
            smooth_mono_font: true,
            freecam: freecam::Settings::new(true, freecam::DEFAULT_SPEED),
            zoom: ZoomSettings::default(),
            autofish: autofish::Settings::default(),
            autoclicker: AutoClickerSettings::default(),
            xray: xray::Settings::default(),
            bridging_enabled: false,
            gamma: GammaSettings::default(),
            nofog: NoFogSettings::default(),
            esp: EspSettings::default(),
            mob_esp: MobEspSettings::default(),
            block_esp: BlockEspSettings::default(),
            chunk_borders: ChunkBordersSettings::default(),
            shulker_view: ShulkerViewSettings::default(),
            better_tooltips: BetterTooltipsSettings::default(),
            waypoints: WaypointSettings::default(),
            elytra: ElytraSettings::default(),
            newchunks: NewChunksSettings::default(),
            boatfly: BoatFlySettings::default(),
            timer: TimerSettings::default(),
            scaffold: ScaffoldSettings::default(),
        };
        cfg.enforce_safe_mode();
        cfg
    }
}

impl SuiteConfig {
    /// When Safe Mode is active, disables all non-render features (Movement & Interaction)
    /// while leaving pure render tweaks (including Freecam, Zoom, ESPs, Chunk Borders, Tooltips) untouched.
    pub fn enforce_safe_mode(&mut self) {
        if self.safe_mode {
            self.timer.enabled = false;
            self.scaffold.enabled = false;
            self.boatfly.enabled = false;
            self.autofish.enabled = false;
            self.autoclicker.enabled = false;
            self.bridging_enabled = false;
        }
    }

    /// Serializes the full suite configuration to a clean, human-editable TOML document.
    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(4096);
        out.push_str("# Souvenir configuration\n");
        out.push_str("# Saved automatically in <game_folder>/config/souvenir.toml\n\n");

        out.push_str("[general]\n");
        out.push_str(&format!("chat_feedback = {}\n", self.chat_feedback));
        out.push_str(&format!("safe_mode = {}\n", self.safe_mode));
        out.push_str(&format!("smooth_mono_font = {}\n\n", self.smooth_mono_font));

        out.push_str("[freecam]\n");
        out.push_str(&format!("noclip = {}\n", self.freecam.noclip));
        out.push_str(&format!("speed = {:.2}\n\n", self.freecam.speed));

        out.push_str("[autofish]\n");
        out.push_str(&format!("enabled = {}\n", self.autofish.enabled));
        out.push_str(&format!("recast = {}\n", self.autofish.recast));
        out.push_str(&format!("reel_delay = {}\n", self.autofish.reel_delay));
        out.push_str(&format!(
            "recast_delay = {}\n",
            self.autofish.recast_delay
        ));
        out.push_str(&format!("protect_rod = {}\n", self.autofish.protect_rod));
        out.push_str(&format!(
            "min_durability = {}\n",
            self.autofish.min_durability
        ));
        out.push_str(&format!(
            "detect_motion = {}\n",
            self.autofish.detect_motion
        ));
        out.push_str(&format!("anti_afk = {}\n", self.autofish.anti_afk));
        out.push_str(&format!(
            "afk_interval = {}\n\n",
            self.autofish.afk_interval_secs
        ));

        out.push_str("[xray]\n");
        out.push_str(&format!("enabled = {}\n", self.xray.enabled));
        out.push_str(&format!(
            "valuable_ores = {}\n",
            self.xray.show_valuable_ores
        ));
        out.push_str(&format!("common_ores = {}\n", self.xray.show_common_ores));
        out.push_str(&format!("spawners = {}\n", self.xray.show_spawners));
        out.push_str(&format!("containers = {}\n", self.xray.show_containers));
        out.push_str(&format!("portals = {}\n", self.xray.show_portals));
        out.push_str(&format!("fluids = {}\n", self.xray.show_fluids));
        out.push_str(&format!("redstone = {}\n", self.xray.show_redstone));
        out.push_str(&format!("structures = {}\n\n", self.xray.show_structures));

        out.push_str("[bridging]\n");
        out.push_str(&format!("enabled = {}\n\n", self.bridging_enabled));

        out.push_str("[gamma]\n");
        out.push_str(&format!("enabled = {}\n", self.gamma.enabled));
        out.push_str(&format!("fullbright = {}\n", self.gamma.fullbright));
        out.push_str(&format!("level = {:.2}\n\n", self.gamma.level));

        out.push_str("[nofog]\n");
        out.push_str(&format!("enabled = {}\n", self.nofog.enabled));
        out.push_str(&format!("atmospheric = {}\n", self.nofog.atmospheric));
        out.push_str(&format!("water = {}\n", self.nofog.water));
        out.push_str(&format!("lava = {}\n", self.nofog.lava));
        out.push_str(&format!("powder_snow = {}\n\n", self.nofog.powder_snow));

        out.push_str("[esp]\n");
        out.push_str(&format!("enabled = {}\n", self.esp.enabled));
        out.push_str(&format!("outline = {}\n", self.esp.show_outline));
        out.push_str(&format!("box = {}\n", self.esp.show_box));
        out.push_str(&format!("fill = {}\n", self.esp.show_fill));
        out.push_str(&format!("tracers = {}\n", self.esp.show_tracers));
        out.push_str(&format!("through_walls = {}\n", self.esp.through_walls));
        out.push_str(&format!("nametags = {}\n", self.esp.force_nametags));
        out.push_str(&format!("show_self = {}\n", self.esp.show_self));
        out.push_str(&format!(
            "inherit_nick_color = {}\n",
            self.esp.inherit_nick_color
        ));
        out.push_str(&format!("range = {:.1}\n", self.esp.range));
        out.push_str(&format!("line_width = {:.2}\n", self.esp.line_width));
        out.push_str(&format!("fill_alpha = {:.2}\n", self.esp.fill_alpha));
        out.push_str(&format!("color = \"#{:06X}\"\n", self.esp.color & 0x00FF_FFFF));
        out.push_str(&format!(
            "sneak_color = \"#{:06X}\"\n\n",
            self.esp.sneak_color & 0x00FF_FFFF
        ));

        out.push_str("[block_esp]\n");
        out.push_str(&format!("enabled = {}\n", self.block_esp.enabled));
        out.push_str(&format!("spawners = {}\n", self.block_esp.show_spawners));
        out.push_str(&format!("chests = {}\n", self.block_esp.show_chests));
        out.push_str(&format!("portals = {}\n", self.block_esp.show_portals));
        out.push_str(&format!("sculk = {}\n", self.block_esp.show_sculk));
        out.push_str(&format!("special = {}\n", self.block_esp.show_special));
        out.push_str(&format!("ores = {}\n", self.block_esp.show_ores));
        out.push_str(&format!("box = {}\n", self.block_esp.show_box));
        out.push_str(&format!("fill = {}\n", self.block_esp.show_fill));
        out.push_str(&format!("tracers = {}\n", self.block_esp.show_tracers));
        out.push_str(&format!(
            "through_walls = {}\n",
            self.block_esp.through_walls
        ));
        out.push_str(&format!("range = {:.1}\n", self.block_esp.range));
        out.push_str(&format!("line_width = {:.2}\n", self.block_esp.line_width));
        out.push_str(&format!("fill_alpha = {:.2}\n", self.block_esp.fill_alpha));
        out.push_str(&format!(
            "spawner_color = \"#{:06X}\"\n",
            self.block_esp.spawner_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "chest_color = \"#{:06X}\"\n",
            self.block_esp.chest_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "portal_color = \"#{:06X}\"\n",
            self.block_esp.portal_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "sculk_color = \"#{:06X}\"\n",
            self.block_esp.sculk_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "special_color = \"#{:06X}\"\n",
            self.block_esp.special_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "ore_color = \"#{:06X}\"\n\n",
            self.block_esp.ore_color & 0x00FF_FFFF
        ));

        out.push_str("[waypoints]\n");
        out.push_str(&format!("enabled = {}\n", self.waypoints.enabled));
        out.push_str(&format!("labels = {}\n", self.waypoints.show_labels));
        out.push_str(&format!("coords = {}\n", self.waypoints.show_coords));
        out.push_str(&format!("beacon = {}\n", self.waypoints.show_beacon));
        out.push_str(&format!("box = {}\n", self.waypoints.show_box));
        out.push_str(&format!("tracers = {}\n", self.waypoints.show_tracers));
        out.push_str(&format!(
            "through_walls = {}\n",
            self.waypoints.through_walls
        ));
        out.push_str(&format!(
            "current_world_only = {}\n",
            self.waypoints.current_world_only
        ));
        out.push_str(&format!("nether_sync = {}\n", self.waypoints.nether_sync));
        out.push_str(&format!("auto_death = {}\n", self.waypoints.auto_death));
        out.push_str(&format!(
            "max_distance = {:.1}\n",
            self.waypoints.max_distance
        ));
        out.push_str(&format!("line_width = {:.2}\n", self.waypoints.line_width));
        out.push_str(&format!(
            "default_color = \"#{:06X}\"\n\n",
            self.waypoints.default_color & 0x00FF_FFFF
        ));

        out.push_str("[elytra_finder]\n");
        out.push_str(&format!("enabled = {}\n", self.elytra.enabled));
        out.push_str(&format!("end_only = {}\n", self.elytra.end_only));
        out.push_str(&format!("show_elytra = {}\n", self.elytra.show_elytra));
        out.push_str(&format!("show_ships = {}\n", self.elytra.show_ships));
        out.push_str(&format!("show_cities = {}\n", self.elytra.show_cities));
        out.push_str(&format!(
            "show_predicted = {}\n",
            self.elytra.show_predicted
        ));
        out.push_str(&format!("box = {}\n", self.elytra.show_box));
        out.push_str(&format!("beacon = {}\n", self.elytra.show_beacon));
        out.push_str(&format!("tracers = {}\n", self.elytra.show_tracers));
        out.push_str(&format!("hud = {}\n", self.elytra.show_hud));
        out.push_str(&format!("chat_alerts = {}\n", self.elytra.chat_alerts));
        out.push_str(&format!(
            "through_walls = {}\n",
            self.elytra.through_walls
        ));
        out.push_str(&format!("range = {:.1}\n", self.elytra.range));
        out.push_str(&format!("line_width = {:.2}\n", self.elytra.line_width));
        out.push_str(&format!(
            "elytra_color = \"#{:06X}\"\n",
            self.elytra.elytra_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "ship_color = \"#{:06X}\"\n",
            self.elytra.ship_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "city_color = \"#{:06X}\"\n",
            self.elytra.city_color & 0x00FF_FFFF
        ));
        match self.elytra.custom_seed {
            Some(seed) => out.push_str(&format!("seed = \"{seed}\"\n\n")),
            None => out.push_str("seed = \"\"\n\n"),
        }

        out.push_str("[new_chunks]\n");
        out.push_str(&format!("enabled = {}\n", self.newchunks.enabled));
        out.push_str(&format!("show_new = {}\n", self.newchunks.show_new));
        out.push_str(&format!("show_old = {}\n", self.newchunks.show_old));
        out.push_str(&format!(
            "follow_player_y = {}\n",
            self.newchunks.follow_player_y
        ));
        out.push_str(&format!("render_y = {:.1}\n", self.newchunks.render_y));
        out.push_str(&format!("fill = {}\n", self.newchunks.show_fill));
        out.push_str(&format!("outline = {}\n", self.newchunks.show_outline));
        out.push_str(&format!(
            "through_walls = {}\n",
            self.newchunks.through_walls
        ));
        out.push_str(&format!("range = {:.1}\n", self.newchunks.range));
        out.push_str(&format!("fill_alpha = {:.2}\n", self.newchunks.fill_alpha));
        out.push_str(&format!("line_width = {:.2}\n", self.newchunks.line_width));
        out.push_str(&format!(
            "new_color = \"#{:06X}\"\n",
            self.newchunks.new_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "old_color = \"#{:06X}\"\n\n",
            self.newchunks.old_color & 0x00FF_FFFF
        ));

        out.push_str("[boat_fly]\n");
        out.push_str(&format!("enabled = {}\n", self.boatfly.enabled));
        out.push_str(&format!(
            "horizontal_speed = {:.2}\n",
            self.boatfly.horizontal_speed
        ));
        out.push_str(&format!(
            "vertical_speed = {:.2}\n",
            self.boatfly.vertical_speed
        ));
        out.push_str(&format!("hover = {}\n", self.boatfly.hover));
        out.push_str(&format!("glide_speed = {:.2}\n", self.boatfly.glide_speed));
        out.push_str(&format!("lock_yaw = {}\n", self.boatfly.lock_yaw));
        out.push_str(&format!("anti_kick = {}\n", self.boatfly.anti_kick));
        out.push_str(&format!("cancel_fall = {}\n\n", self.boatfly.cancel_fall));

        out.push_str("[timer]\n");
        out.push_str(&format!("enabled = {}\n", self.timer.enabled));
        out.push_str(&format!("speed = {:.2}\n\n", self.timer.speed));

        out.push_str("[scaffold]\n");
        out.push_str(&format!("enabled = {}\n", self.scaffold.enabled));
        out.push_str(&format!("auto_switch = {}\n", self.scaffold.auto_switch));
        out.push_str(&format!("safe_walk = {}\n", self.scaffold.safe_walk));
        out.push_str(&format!("tower = {}\n", self.scaffold.tower));
        out.push_str(&format!("keep_y = {}\n", self.scaffold.keep_y));
        out.push_str(&format!("swing_hand = {}\n", self.scaffold.swing_hand));
        out.push_str(&format!("place_delay = {}\n\n", self.scaffold.place_delay));

        out.push_str("[zoom]\n");
        out.push_str(&format!("enabled = {}\n", self.zoom.enabled));
        out.push_str(&format!("factor = {:.2}\n", self.zoom.factor));
        out.push_str(&format!("smooth = {}\n", self.zoom.smooth));
        out.push_str(&format!("scroll_zoom = {}\n", self.zoom.scroll_zoom));
        out.push_str(&format!("toggle_mode = {}\n", self.zoom.toggle_mode));
        out.push_str(&format!(
            "scale_sensitivity = {}\n\n",
            self.zoom.scale_sensitivity
        ));

        out.push_str("[auto_clicker]\n");
        out.push_str(&format!("enabled = {}\n", self.autoclicker.enabled));
        out.push_str(&format!("left_click = {}\n", self.autoclicker.left_click));
        out.push_str(&format!("right_click = {}\n", self.autoclicker.right_click));
        out.push_str(&format!("hold_only = {}\n", self.autoclicker.hold_only));
        out.push_str(&format!(
            "weapon_cooldown = {}\n",
            self.autoclicker.weapon_cooldown
        ));
        out.push_str(&format!("min_cps = {:.1}\n", self.autoclicker.min_cps));
        out.push_str(&format!("max_cps = {:.1}\n\n", self.autoclicker.max_cps));

        out.push_str("[mob_esp]\n");
        out.push_str(&format!("enabled = {}\n", self.mob_esp.enabled));
        out.push_str(&format!("hostile = {}\n", self.mob_esp.show_hostile));
        out.push_str(&format!("passive = {}\n", self.mob_esp.show_passive));
        out.push_str(&format!("bosses = {}\n", self.mob_esp.show_bosses));
        out.push_str(&format!("items = {}\n", self.mob_esp.show_items));
        out.push_str(&format!("outline = {}\n", self.mob_esp.show_outline));
        out.push_str(&format!("box = {}\n", self.mob_esp.show_box));
        out.push_str(&format!("fill = {}\n", self.mob_esp.show_fill));
        out.push_str(&format!("tracers = {}\n", self.mob_esp.show_tracers));
        out.push_str(&format!("through_walls = {}\n", self.mob_esp.through_walls));
        out.push_str(&format!("range = {:.1}\n", self.mob_esp.range));
        out.push_str(&format!("line_width = {:.2}\n", self.mob_esp.line_width));
        out.push_str(&format!("fill_alpha = {:.2}\n", self.mob_esp.fill_alpha));
        out.push_str(&format!(
            "hostile_color = \"#{:06X}\"\n",
            self.mob_esp.hostile_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "passive_color = \"#{:06X}\"\n",
            self.mob_esp.passive_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "boss_color = \"#{:06X}\"\n",
            self.mob_esp.boss_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "item_color = \"#{:06X}\"\n\n",
            self.mob_esp.item_color & 0x00FF_FFFF
        ));

        out.push_str("[chunk_borders]\n");
        out.push_str(&format!("enabled = {}\n", self.chunk_borders.enabled));
        out.push_str(&format!("radius = {}\n", self.chunk_borders.radius));
        out.push_str(&format!(
            "sections = {}\n",
            self.chunk_borders.show_sections
        ));
        out.push_str(&format!("subgrid = {}\n", self.chunk_borders.show_subgrid));
        out.push_str(&format!(
            "through_walls = {}\n",
            self.chunk_borders.through_walls
        ));
        out.push_str(&format!(
            "line_width = {:.2}\n",
            self.chunk_borders.line_width
        ));
        out.push_str(&format!(
            "corner_color = \"#{:06X}\"\n",
            self.chunk_borders.corner_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "border_color = \"#{:06X}\"\n",
            self.chunk_borders.border_color & 0x00FF_FFFF
        ));
        out.push_str(&format!(
            "subgrid_color = \"#{:06X}\"\n\n",
            self.chunk_borders.subgrid_color & 0x00FF_FFFF
        ));

        out.push_str("[shulker_view]\n");
        out.push_str(&format!("enabled = {}\n", self.shulker_view.enabled));
        out.push_str(&format!("show_empty = {}\n", self.shulker_view.show_empty));
        out.push_str(&format!(
            "decorations = {}\n",
            self.shulker_view.show_decorations
        ));
        out.push_str(&format!(
            "color_tint = {}\n\n",
            self.shulker_view.color_tint
        ));

        out.push_str("[better_tooltips]\n");
        out.push_str(&format!("enabled = {}\n", self.better_tooltips.enabled));
        out.push_str(&format!(
            "durability = {}\n",
            self.better_tooltips.show_durability
        ));
        out.push_str(&format!("food = {}\n", self.better_tooltips.show_food));
        out.push_str(&format!(
            "burn_time = {}\n",
            self.better_tooltips.show_burn_time
        ));
        out.push_str(&format!(
            "compost = {}\n",
            self.better_tooltips.show_compost
        ));
        out.push_str(&format!(
            "repair_cost = {}\n",
            self.better_tooltips.show_repair_cost
        ));
        out.push_str(&format!(
            "stack_info = {}\n",
            self.better_tooltips.show_stack_info
        ));
        out
    }

    /// Parses a TOML configuration document, falling back to defaults for missing or invalid keys.
    pub fn from_toml(input: &str) -> Self {
        let mut cfg = Self::default();
        let mut section = String::new();
        let mut saw_esp_section = false;
        let mut saw_esp_outline = false;

        for raw_line in input.lines() {
            let line = strip_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = inner.trim().to_ascii_lowercase();
                if section == "esp" {
                    saw_esp_section = true;
                }
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim().to_ascii_lowercase();
            let val = raw_val.trim();

            match (section.as_str(), key.as_str()) {
                ("general", "chat_feedback") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.chat_feedback = b;
                    }
                }
                ("general", "safe_mode") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.safe_mode = b;
                    }
                }
                ("general", "smooth_mono_font") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.smooth_mono_font = b;
                    }
                }
                ("freecam", "noclip") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.freecam.noclip = b;
                    }
                }
                ("freecam", "speed") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.freecam.speed = v.clamp(freecam::MIN_SPEED, freecam::MAX_SPEED);
                    }
                }
                ("autofish", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.enabled = b;
                    }
                }
                ("autofish", "recast") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.recast = b;
                    }
                }
                ("autofish", "reel_delay") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.reel_delay = autofish::Settings::clamp_ticks(
                            v,
                            autofish::MIN_REEL_DELAY,
                            autofish::MAX_REEL_DELAY,
                            autofish::DEFAULT_REEL_DELAY,
                        );
                    }
                }
                ("autofish", "recast_delay") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.recast_delay = autofish::Settings::clamp_ticks(
                            v,
                            autofish::MIN_RECAST_DELAY,
                            autofish::MAX_RECAST_DELAY,
                            autofish::DEFAULT_RECAST_DELAY,
                        );
                    }
                }
                ("autofish", "protect_rod") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.protect_rod = b;
                    }
                }
                ("autofish", "min_durability") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.min_durability = autofish::Settings::clamp_ticks(
                            v,
                            autofish::MIN_DURABILITY_LIMIT,
                            autofish::MAX_DURABILITY_LIMIT,
                            autofish::DEFAULT_MIN_DURABILITY,
                        );
                    }
                }
                ("autofish", "detect_motion") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.detect_motion = b;
                    }
                }
                ("autofish", "anti_afk") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.anti_afk = b;
                    }
                }
                ("autofish", "afk_interval") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.afk_interval_secs = autofish::Settings::clamp_ticks(
                            v,
                            autofish::MIN_AFK_INTERVAL_SECS,
                            autofish::MAX_AFK_INTERVAL_SECS,
                            autofish::DEFAULT_AFK_INTERVAL_SECS,
                        );
                    }
                }
                ("xray", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.enabled = b;
                    }
                }
                ("xray", "valuable_ores") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_valuable_ores = b;
                    }
                }
                ("xray", "common_ores") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_common_ores = b;
                    }
                }
                ("xray", "spawners") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_spawners = b;
                    }
                }
                ("xray", "containers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_containers = b;
                    }
                }
                ("xray", "portals") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_portals = b;
                    }
                }
                ("xray", "fluids") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_fluids = b;
                    }
                }
                ("xray", "redstone") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_redstone = b;
                    }
                }
                ("xray", "structures") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_structures = b;
                    }
                }
                ("bridging", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.bridging_enabled = b;
                    }
                }
                ("gamma", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.gamma.enabled = b;
                    }
                }
                ("gamma", "fullbright") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.gamma.fullbright = b;
                    }
                }
                ("gamma", "level") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.gamma.level = GammaSettings::clamp_level(v);
                    }
                }
                ("nofog", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.enabled = b;
                    }
                }
                ("nofog", "atmospheric") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.atmospheric = b;
                    }
                }
                ("nofog", "water") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.water = b;
                    }
                }
                ("nofog", "lava") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.lava = b;
                    }
                }
                ("nofog", "powder_snow") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.powder_snow = b;
                    }
                }
                ("esp", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.enabled = b;
                    }
                }
                ("esp", "outline") => {
                    saw_esp_outline = true;
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_outline = b;
                    }
                }
                ("esp", "box") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_box = b;
                    }
                }
                ("esp", "fill") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_fill = b;
                    }
                }
                ("esp", "tracers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_tracers = b;
                    }
                }
                ("esp", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.through_walls = b;
                    }
                }
                ("esp", "nametags") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.force_nametags = b;
                    }
                }
                ("esp", "show_self") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_self = b;
                    }
                }
                ("esp", "inherit_nick_color") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.inherit_nick_color = b;
                    }
                }
                ("esp", "range") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.esp.range = EspSettings::clamp_range(v);
                    }
                }
                ("esp", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.esp.line_width = EspSettings::clamp_line_width(v);
                    }
                }
                ("esp", "fill_alpha") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.esp.fill_alpha = EspSettings::clamp_fill_alpha(v);
                    }
                }
                ("esp", "color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.esp.color = c;
                    }
                }
                ("esp", "sneak_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.esp.sneak_color = c;
                    }
                }
                ("block_esp", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.enabled = b;
                    }
                }
                ("block_esp", "spawners") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_spawners = b;
                    }
                }
                ("block_esp", "chests") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_chests = b;
                    }
                }
                ("block_esp", "portals") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_portals = b;
                    }
                }
                ("block_esp", "sculk") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_sculk = b;
                    }
                }
                ("block_esp", "special") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_special = b;
                    }
                }
                ("block_esp", "ores") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_ores = b;
                    }
                }
                ("block_esp", "box") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_box = b;
                    }
                }
                ("block_esp", "fill") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_fill = b;
                    }
                }
                ("block_esp", "tracers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.show_tracers = b;
                    }
                }
                ("block_esp", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.block_esp.through_walls = b;
                    }
                }
                ("block_esp", "range") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.block_esp.range = BlockEspSettings::clamp_range(v);
                    }
                }
                ("block_esp", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.block_esp.line_width = BlockEspSettings::clamp_line_width(v);
                    }
                }
                ("block_esp", "fill_alpha") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.block_esp.fill_alpha = BlockEspSettings::clamp_fill_alpha(v);
                    }
                }
                ("block_esp", "spawner_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.block_esp.spawner_color = c;
                    }
                }
                ("block_esp", "chest_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.block_esp.chest_color = c;
                    }
                }
                ("block_esp", "portal_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.block_esp.portal_color = c;
                    }
                }
                ("block_esp", "sculk_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.block_esp.sculk_color = c;
                    }
                }
                ("block_esp", "special_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.block_esp.special_color = c;
                    }
                }
                ("block_esp", "ore_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.block_esp.ore_color = c;
                    }
                }
                ("elytra_finder", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.enabled = b;
                    }
                }
                ("elytra_finder", "end_only") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.end_only = b;
                    }
                }
                ("elytra_finder", "show_elytra") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_elytra = b;
                    }
                }
                ("elytra_finder", "show_ships") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_ships = b;
                    }
                }
                ("elytra_finder", "show_cities") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_cities = b;
                    }
                }
                ("elytra_finder", "show_predicted") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_predicted = b;
                    }
                }
                ("elytra_finder", "box") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_box = b;
                    }
                }
                ("elytra_finder", "beacon") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_beacon = b;
                    }
                }
                ("elytra_finder", "tracers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_tracers = b;
                    }
                }
                ("elytra_finder", "hud") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.show_hud = b;
                    }
                }
                ("elytra_finder", "chat_alerts") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.chat_alerts = b;
                    }
                }
                ("elytra_finder", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.elytra.through_walls = b;
                    }
                }
                ("elytra_finder", "range") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.elytra.range = ElytraSettings::clamp_range(v);
                    }
                }
                ("elytra_finder", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.elytra.line_width = ElytraSettings::clamp_line_width(v);
                    }
                }
                ("elytra_finder", "elytra_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.elytra.elytra_color = c;
                    }
                }
                ("elytra_finder", "ship_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.elytra.ship_color = c;
                    }
                }
                ("elytra_finder", "city_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.elytra.city_color = c;
                    }
                }
                ("elytra_finder", "seed") => {
                    cfg.elytra.custom_seed = parse_seed_str(val);
                }
                ("new_chunks", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.enabled = b;
                    }
                }
                ("new_chunks", "show_new") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.show_new = b;
                    }
                }
                ("new_chunks", "show_old") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.show_old = b;
                    }
                }
                ("new_chunks", "follow_player_y") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.follow_player_y = b;
                    }
                }
                ("new_chunks", "render_y") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.newchunks.render_y = NewChunksSettings::clamp_render_y(v);
                    }
                }
                ("new_chunks", "fill") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.show_fill = b;
                    }
                }
                ("new_chunks", "outline") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.show_outline = b;
                    }
                }
                ("new_chunks", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.newchunks.through_walls = b;
                    }
                }
                ("new_chunks", "range") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.newchunks.range = NewChunksSettings::clamp_range(v);
                    }
                }
                ("new_chunks", "fill_alpha") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.newchunks.fill_alpha = NewChunksSettings::clamp_fill_alpha(v);
                    }
                }
                ("new_chunks", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.newchunks.line_width = NewChunksSettings::clamp_line_width(v);
                    }
                }
                ("new_chunks", "new_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.newchunks.new_color = c;
                    }
                }
                ("new_chunks", "old_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.newchunks.old_color = c;
                    }
                }
                ("boat_fly", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.boatfly.enabled = b;
                    }
                }
                ("boat_fly", "horizontal_speed") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.boatfly.horizontal_speed = BoatFlySettings::clamp_h_speed(v);
                    }
                }
                ("boat_fly", "vertical_speed") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.boatfly.vertical_speed = BoatFlySettings::clamp_v_speed(v);
                    }
                }
                ("boat_fly", "hover") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.boatfly.hover = b;
                    }
                }
                ("boat_fly", "glide_speed") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.boatfly.glide_speed = BoatFlySettings::clamp_glide(v);
                    }
                }
                ("boat_fly", "lock_yaw") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.boatfly.lock_yaw = b;
                    }
                }
                ("boat_fly", "anti_kick") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.boatfly.anti_kick = b;
                    }
                }
                ("boat_fly", "cancel_fall") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.boatfly.cancel_fall = b;
                    }
                }
                ("timer", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.timer.enabled = b;
                    }
                }
                ("timer", "speed") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.timer.speed = TimerSettings::clamp_speed(v);
                    }
                }
                ("scaffold", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.scaffold.enabled = b;
                    }
                }
                ("scaffold", "auto_switch") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.scaffold.auto_switch = b;
                    }
                }
                ("scaffold", "safe_walk") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.scaffold.safe_walk = b;
                    }
                }
                ("scaffold", "tower") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.scaffold.tower = b;
                    }
                }
                ("scaffold", "keep_y") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.scaffold.keep_y = b;
                    }
                }
                ("scaffold", "swing_hand") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.scaffold.swing_hand = b;
                    }
                }
                ("scaffold", "place_delay") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.scaffold.place_delay = ScaffoldSettings::clamp_delay(v);
                    }
                }
                ("waypoints", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.enabled = b;
                    }
                }
                ("waypoints", "labels") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.show_labels = b;
                    }
                }
                ("waypoints", "coords") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.show_coords = b;
                    }
                }
                ("waypoints", "beacon") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.show_beacon = b;
                    }
                }
                ("waypoints", "box") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.show_box = b;
                    }
                }
                ("waypoints", "tracers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.show_tracers = b;
                    }
                }
                ("waypoints", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.through_walls = b;
                    }
                }
                ("waypoints", "current_world_only") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.current_world_only = b;
                    }
                }
                ("waypoints", "nether_sync") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.nether_sync = b;
                    }
                }
                ("waypoints", "auto_death") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.waypoints.auto_death = b;
                    }
                }
                ("waypoints", "max_distance") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.waypoints.max_distance = v;
                        cfg.waypoints = cfg.waypoints.clamped();
                    }
                }
                ("waypoints", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.waypoints.line_width = v as f32;
                        cfg.waypoints = cfg.waypoints.clamped();
                    }
                }
                ("waypoints", "default_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.waypoints.default_color = c;
                    }
                }
                ("zoom", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.zoom.enabled = b;
                    }
                }
                ("zoom", "factor") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.zoom.factor = ZoomSettings::clamp_factor(v);
                    }
                }
                ("zoom", "smooth") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.zoom.smooth = b;
                    }
                }
                ("zoom", "scroll_zoom") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.zoom.scroll_zoom = b;
                    }
                }
                ("zoom", "toggle_mode") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.zoom.toggle_mode = b;
                    }
                }
                ("zoom", "scale_sensitivity") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.zoom.scale_sensitivity = b;
                    }
                }
                ("auto_clicker", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autoclicker.enabled = b;
                    }
                }
                ("auto_clicker", "left_click") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autoclicker.left_click = b;
                    }
                }
                ("auto_clicker", "right_click") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autoclicker.right_click = b;
                    }
                }
                ("auto_clicker", "hold_only") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autoclicker.hold_only = b;
                    }
                }
                ("auto_clicker", "weapon_cooldown") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autoclicker.weapon_cooldown = b;
                    }
                }
                ("auto_clicker", "min_cps") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autoclicker.min_cps = AutoClickerSettings::clamp_cps(
                            v,
                            crate::autoclicker::AUTOCLICK_DEFAULT_MIN_CPS,
                        );
                    }
                }
                ("auto_clicker", "max_cps") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autoclicker.max_cps = AutoClickerSettings::clamp_cps(
                            v,
                            crate::autoclicker::AUTOCLICK_DEFAULT_MAX_CPS,
                        );
                    }
                }
                ("mob_esp", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.enabled = b;
                    }
                }
                ("mob_esp", "hostile") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_hostile = b;
                    }
                }
                ("mob_esp", "passive") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_passive = b;
                    }
                }
                ("mob_esp", "bosses") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_bosses = b;
                    }
                }
                ("mob_esp", "items") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_items = b;
                    }
                }
                ("mob_esp", "outline") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_outline = b;
                    }
                }
                ("mob_esp", "box") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_box = b;
                    }
                }
                ("mob_esp", "fill") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_fill = b;
                    }
                }
                ("mob_esp", "tracers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.show_tracers = b;
                    }
                }
                ("mob_esp", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.mob_esp.through_walls = b;
                    }
                }
                ("mob_esp", "range") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.mob_esp.range = MobEspSettings::clamp_range(v);
                    }
                }
                ("mob_esp", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.mob_esp.line_width = MobEspSettings::clamp_line_width(v);
                    }
                }
                ("mob_esp", "fill_alpha") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.mob_esp.fill_alpha = MobEspSettings::clamp_fill_alpha(v);
                    }
                }
                ("mob_esp", "hostile_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.mob_esp.hostile_color = c;
                    }
                }
                ("mob_esp", "passive_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.mob_esp.passive_color = c;
                    }
                }
                ("mob_esp", "boss_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.mob_esp.boss_color = c;
                    }
                }
                ("mob_esp", "item_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.mob_esp.item_color = c;
                    }
                }
                ("chunk_borders", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.chunk_borders.enabled = b;
                    }
                }
                ("chunk_borders", "radius") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.chunk_borders.radius = ChunkBordersSettings::clamp_radius(v);
                    }
                }
                ("chunk_borders", "sections") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.chunk_borders.show_sections = b;
                    }
                }
                ("chunk_borders", "subgrid") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.chunk_borders.show_subgrid = b;
                    }
                }
                ("chunk_borders", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.chunk_borders.through_walls = b;
                    }
                }
                ("chunk_borders", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.chunk_borders.line_width = ChunkBordersSettings::clamp_line_width(v);
                    }
                }
                ("chunk_borders", "corner_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.chunk_borders.corner_color = c;
                    }
                }
                ("chunk_borders", "border_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.chunk_borders.border_color = c;
                    }
                }
                ("chunk_borders", "subgrid_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.chunk_borders.subgrid_color = c;
                    }
                }
                ("shulker_view", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.shulker_view.enabled = b;
                    }
                }
                ("shulker_view", "show_empty") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.shulker_view.show_empty = b;
                    }
                }
                ("shulker_view", "decorations") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.shulker_view.show_decorations = b;
                    }
                }
                ("shulker_view", "color_tint") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.shulker_view.color_tint = b;
                    }
                }
                ("better_tooltips", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.enabled = b;
                    }
                }
                ("better_tooltips", "durability") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.show_durability = b;
                    }
                }
                ("better_tooltips", "food") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.show_food = b;
                    }
                }
                ("better_tooltips", "burn_time") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.show_burn_time = b;
                    }
                }
                ("better_tooltips", "compost") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.show_compost = b;
                    }
                }
                ("better_tooltips", "repair_cost") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.show_repair_cost = b;
                    }
                }
                ("better_tooltips", "stack_info") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.better_tooltips.show_stack_info = b;
                    }
                }
                _ => {}
            }
        }

        // Smooth migration from pre-v1.5 configs that had box/fill ESP without `outline`:
        // switch to glowing outlines + show_self while keeping all other ESP settings intact.
        if saw_esp_section && !saw_esp_outline {
            cfg.esp.show_outline = true;
            cfg.esp.show_box = false;
            cfg.esp.show_fill = false;
            cfg.esp.show_self = true;
        }

        cfg.autofish.chat_feedback = cfg.chat_feedback;
        cfg.enforce_safe_mode();
        cfg
    }
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_f64(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse_color(raw: &str) -> Option<u32> {
    let unquoted = raw.trim().trim_matches('"').trim_matches('\'');
    let hex = unquoted
        .strip_prefix('#')
        .or_else(|| unquoted.strip_prefix("0x"))
        .or_else(|| unquoted.strip_prefix("0X"))
        .unwrap_or(unquoted);
    if hex.len() == 6 || hex.len() == 8 {
        u32::from_str_radix(hex, 16)
            .ok()
            .map(|c| c & 0x00FF_FFFF)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_suite_settings_through_toml() {
        let mut cfg = SuiteConfig::default();
        assert!(cfg.safe_mode, "Safe Mode must default to true");
        cfg.safe_mode = false;
        cfg.smooth_mono_font = false;
        cfg.chat_feedback = false;
        cfg.freecam.noclip = false;
        cfg.freecam.speed = 2.25;
        cfg.zoom.enabled = false;
        cfg.zoom.factor = 6.5;
        cfg.zoom.smooth = false;
        cfg.zoom.scroll_zoom = false;
        cfg.zoom.toggle_mode = true;
        cfg.zoom.scale_sensitivity = false;
        cfg.autoclicker.enabled = true;
        cfg.autoclicker.left_click = false;
        cfg.autoclicker.right_click = true;
        cfg.autoclicker.hold_only = false;
        cfg.autoclicker.weapon_cooldown = false;
        cfg.autoclicker.min_cps = 6.0;
        cfg.autoclicker.max_cps = 14.5;
        cfg.mob_esp.enabled = true;
        cfg.mob_esp.show_passive = true;
        cfg.mob_esp.show_items = true;
        cfg.mob_esp.range = 160.0;
        cfg.mob_esp.boss_color = 0x0012_3456;
        cfg.chunk_borders.enabled = true;
        cfg.chunk_borders.radius = 2;
        cfg.chunk_borders.show_sections = false;
        cfg.chunk_borders.through_walls = true;
        cfg.chunk_borders.corner_color = 0x00AA_BBCC;
        cfg.shulker_view.enabled = false;
        cfg.shulker_view.show_empty = true;
        cfg.shulker_view.show_decorations = false;
        cfg.shulker_view.color_tint = false;
        cfg.better_tooltips.enabled = false;
        cfg.better_tooltips.show_food = false;
        cfg.better_tooltips.show_burn_time = false;
        cfg.autofish.enabled = false;
        cfg.autofish.recast = false;
        cfg.autofish.reel_delay = 9;
        cfg.autofish.recast_delay = 22;
        cfg.autofish.protect_rod = false;
        cfg.autofish.min_durability = 11;
        cfg.autofish.detect_motion = false;
        cfg.autofish.anti_afk = false;
        cfg.autofish.afk_interval_secs = 45;
        cfg.autofish.chat_feedback = false;
        cfg.xray.enabled = true;
        cfg.xray.show_valuable_ores = false;
        cfg.xray.show_fluids = true;
        cfg.bridging_enabled = false;
        cfg.gamma.enabled = true;
        cfg.gamma.fullbright = false;
        cfg.gamma.level = 7.5;
        cfg.nofog.enabled = true;
        cfg.nofog.water = false;
        cfg.esp.enabled = true;
        cfg.esp.show_outline = false;
        cfg.esp.show_box = true;
        cfg.esp.show_fill = true;
        cfg.esp.show_self = false;
        cfg.esp.inherit_nick_color = false;
        cfg.esp.show_tracers = true;
        cfg.esp.through_walls = false;
        cfg.esp.range = 200.0;
        cfg.esp.line_width = 3.5;
        cfg.esp.fill_alpha = 0.45;
        cfg.esp.color = 0x0038_BDF8;
        cfg.esp.sneak_color = 0x00AA_55FF;
        cfg.block_esp.enabled = true;
        cfg.block_esp.show_spawners = false;
        cfg.block_esp.show_ores = true;
        cfg.block_esp.show_tracers = true;
        cfg.block_esp.range = 144.0;
        cfg.block_esp.line_width = 3.0;
        cfg.block_esp.fill_alpha = 0.35;
        cfg.block_esp.spawner_color = 0x0011_2233;
        cfg.block_esp.portal_color = 0x0044_5566;
        cfg.waypoints.enabled = false;
        cfg.waypoints.show_labels = false;
        cfg.waypoints.show_coords = false;
        cfg.waypoints.show_beacon = false;
        cfg.waypoints.show_box = false;
        cfg.waypoints.show_tracers = true;
        cfg.waypoints.through_walls = false;
        cfg.waypoints.current_world_only = false;
        cfg.waypoints.nether_sync = false;
        cfg.waypoints.auto_death = false;
        cfg.waypoints.max_distance = 2500.0;
        cfg.waypoints.line_width = 3.5;
        cfg.waypoints.default_color = 0x00FA_CC15;
        cfg.elytra.enabled = true;
        cfg.elytra.end_only = false;
        cfg.elytra.show_cities = false;
        cfg.elytra.show_predicted = false;
        cfg.elytra.show_beacon = false;
        cfg.elytra.range = 3200.0;
        cfg.elytra.line_width = 4.0;
        cfg.elytra.elytra_color = 0x0022_C55E;
        cfg.elytra.ship_color = 0x00FF_5555;
        cfg.elytra.city_color = 0x0060_A5FA;
        cfg.elytra.custom_seed = Some(-9876543210);
        cfg.newchunks.enabled = true;
        cfg.newchunks.show_new = false;
        cfg.newchunks.show_old = true;
        cfg.newchunks.follow_player_y = false;
        cfg.newchunks.render_y = 64.0;
        cfg.newchunks.show_fill = false;
        cfg.newchunks.show_outline = false;
        cfg.newchunks.through_walls = false;
        cfg.newchunks.range = 512.0;
        cfg.newchunks.fill_alpha = 0.40;
        cfg.newchunks.line_width = 3.0;
        cfg.newchunks.new_color = 0x0022_C55E;
        cfg.newchunks.old_color = 0x00FA_CC15;
        cfg.boatfly.enabled = true;
        cfg.boatfly.horizontal_speed = 1.75;
        cfg.boatfly.vertical_speed = 0.85;
        cfg.boatfly.hover = false;
        cfg.boatfly.glide_speed = 0.05;
        cfg.boatfly.lock_yaw = false;
        cfg.boatfly.anti_kick = false;
        cfg.boatfly.cancel_fall = false;
        cfg.timer.enabled = true;
        cfg.timer.speed = 1.65;
        cfg.scaffold.enabled = true;
        cfg.scaffold.auto_switch = false;
        cfg.scaffold.safe_walk = false;
        cfg.scaffold.tower = false;
        cfg.scaffold.keep_y = true;
        cfg.scaffold.swing_hand = false;
        cfg.scaffold.place_delay = 3;

        let serialized = cfg.to_toml();
        assert!(!serialized.contains("[xray]\nfullbright"));
        let parsed = SuiteConfig::from_toml(&serialized);
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn clamps_out_of_range_and_ignores_legacy_or_garbage_lines() {
        let input = r##"
            [general]
            safe_mode = false

            # Legacy and malformed entries should not break parsing
            [xray]
            enabled = true
            fullbright = true
            unknown_key = 123

            [gamma]
            enabled = true
            level = 999.0

            [esp]
            range = -50
            color = "#12AB34" # inline comment after quoted hex color
            sneak_color = "not_a_color"

            [elytra_finder]
            enabled = true
            range = 99999
            seed = "hello"

            [new_chunks]
            enabled = true
            range = 9999
            render_y = -999
            fill_alpha = 5.0
            line_width = 0.1

            [boat_fly]
            enabled = true
            horizontal_speed = 50.0
            vertical_speed = -5.0
            glide_speed = 2.0

            [timer]
            enabled = true
            speed = 99.0

            [scaffold]
            enabled = true
            place_delay = 50

            [block_esp]
            enabled = true
            range = 9999
            line_width = 0.2
            fill_alpha = 2.0
            portal_color = "#AB12CD"
        "##;
        let parsed = SuiteConfig::from_toml(input);
        assert!(parsed.xray.enabled);
        assert!(parsed.gamma.enabled);
        assert_eq!(parsed.gamma.level, 15.0);
        assert_eq!(parsed.esp.range, 16.0);
        assert_eq!(parsed.esp.color, 0x0012_AB34);
        assert_eq!(parsed.esp.sneak_color, crate::render::ESP_DEFAULT_SNEAK_COLOR);
        assert!(parsed.elytra.enabled);
        assert_eq!(parsed.elytra.range, 5000.0);
        assert_eq!(parsed.elytra.custom_seed, Some(99_162_322));
        assert!(parsed.newchunks.enabled);
        assert_eq!(parsed.newchunks.range, 1024.0);
        assert_eq!(parsed.newchunks.render_y, -64.0);
        assert_eq!(parsed.newchunks.fill_alpha, 0.80);
        assert_eq!(parsed.newchunks.line_width, 1.0);
        assert!(parsed.boatfly.enabled);
        assert_eq!(parsed.boatfly.horizontal_speed, 4.0);
        assert_eq!(parsed.boatfly.vertical_speed, 0.05);
        assert_eq!(parsed.boatfly.glide_speed, 0.25);
        assert!(parsed.timer.enabled);
        assert_eq!(parsed.timer.speed, 5.0);
        assert!(parsed.scaffold.enabled);
        assert_eq!(parsed.scaffold.place_delay, 10);
        assert!(parsed.block_esp.enabled);
        assert_eq!(parsed.block_esp.range, 256.0);
        assert_eq!(parsed.block_esp.line_width, 0.5);
        assert_eq!(parsed.block_esp.fill_alpha, 0.80);
        assert_eq!(parsed.block_esp.portal_color, 0x00AB_12CD);
        // Legacy [esp] without `outline` key migrates cleanly to outline + show_self
        assert!(parsed.esp.show_outline);
        assert!(!parsed.esp.show_box);
        assert!(!parsed.esp.show_fill);
        assert!(parsed.esp.show_self);
    }

    #[test]
    fn safe_mode_disables_non_render_modules_and_preserves_render_tweaks() {
        let mut cfg = SuiteConfig::default();
        cfg.safe_mode = true;
        cfg.xray.enabled = true;
        cfg.gamma.enabled = true;
        cfg.nofog.enabled = true;
        cfg.esp.enabled = true;
        cfg.block_esp.enabled = true;
        cfg.waypoints.enabled = true;
        cfg.elytra.enabled = true;
        cfg.newchunks.enabled = true;
        // Non-render modules
        cfg.timer.enabled = true;
        cfg.scaffold.enabled = true;
        cfg.boatfly.enabled = true;
        cfg.autofish.enabled = true;
        cfg.autoclicker.enabled = true;
        cfg.bridging_enabled = true;

        let serialized = cfg.to_toml();
        let parsed = SuiteConfig::from_toml(&serialized);
        assert!(parsed.safe_mode);
        // Render tweaks preserved
        assert!(parsed.xray.enabled);
        assert!(parsed.gamma.enabled);
        assert!(parsed.nofog.enabled);
        assert!(parsed.esp.enabled);
        assert!(parsed.block_esp.enabled);
        assert!(parsed.waypoints.enabled);
        assert!(parsed.elytra.enabled);
        assert!(parsed.newchunks.enabled);
        // Non-render modules forced off
        assert!(!parsed.timer.enabled);
        assert!(!parsed.scaffold.enabled);
        assert!(!parsed.boatfly.enabled);
        assert!(!parsed.autofish.enabled);
        assert!(!parsed.autoclicker.enabled);
        assert!(!parsed.bridging_enabled);
    }
}
