//! Mob & Entity ESP (Render tweak — allowed in Safe Mode).
//! Supports glowing entity outlines (`entity_outline`), 3D wireframe boxes,
//! translucent box fills, and crosshair tracers grouped by Boss / Hostile / Passive / Item.

pub const MOB_ESP_MIN_RANGE: f64 = 16.0;
pub const MOB_ESP_MAX_RANGE: f64 = 256.0;
pub const MOB_ESP_DEFAULT_RANGE: f64 = 96.0;
pub const MOB_ESP_RANGE_STEP: f64 = 8.0;

pub const MOB_ESP_MIN_LINE_WIDTH: f64 = 0.5;
pub const MOB_ESP_MAX_LINE_WIDTH: f64 = 5.0;
pub const MOB_ESP_DEFAULT_LINE_WIDTH: f32 = 1.0;
pub const MOB_ESP_LINE_WIDTH_STEP: f64 = 0.5;

pub const MOB_ESP_MIN_FILL_ALPHA: f64 = 0.0;
pub const MOB_ESP_MAX_FILL_ALPHA: f64 = 0.80;
pub const MOB_ESP_DEFAULT_FILL_ALPHA: f32 = 0.18;
pub const MOB_ESP_FILL_ALPHA_STEP: f64 = 0.05;

pub const MOB_ESP_DEFAULT_HOSTILE_COLOR: u32 = 0x00FF_5555; // Red
pub const MOB_ESP_DEFAULT_PASSIVE_COLOR: u32 = 0x0022_C55E; // Green
pub const MOB_ESP_DEFAULT_BOSS_COLOR: u32 = 0x00D9_46EF; // Magenta
pub const MOB_ESP_DEFAULT_ITEM_COLOR: u32 = 0x00FA_CC15; // Yellow

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MobCategory {
    Boss,
    Hostile,
    Passive,
    Item,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MobEspSettings {
    pub enabled: bool,
    pub show_hostile: bool,
    pub show_passive: bool,
    pub show_bosses: bool,
    pub show_items: bool,
    pub show_outline: bool,
    pub show_box: bool,
    pub show_fill: bool,
    pub show_tracers: bool,
    pub through_walls: bool,
    pub range: f64,
    pub line_width: f32,
    pub fill_alpha: f32,
    pub hostile_color: u32,
    pub passive_color: u32,
    pub boss_color: u32,
    pub item_color: u32,
}

impl Default for MobEspSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            show_hostile: true,
            show_passive: false,
            show_bosses: true,
            show_items: false,
            show_outline: true,
            show_box: true,
            show_fill: false,
            show_tracers: false,
            through_walls: true,
            range: MOB_ESP_DEFAULT_RANGE,
            line_width: MOB_ESP_DEFAULT_LINE_WIDTH,
            fill_alpha: MOB_ESP_DEFAULT_FILL_ALPHA,
            hostile_color: MOB_ESP_DEFAULT_HOSTILE_COLOR,
            passive_color: MOB_ESP_DEFAULT_PASSIVE_COLOR,
            boss_color: MOB_ESP_DEFAULT_BOSS_COLOR,
            item_color: MOB_ESP_DEFAULT_ITEM_COLOR,
        }
    }
}

impl MobEspSettings {
    pub fn clamp_range(v: f64) -> f64 {
        if v.is_finite() {
            v.clamp(MOB_ESP_MIN_RANGE, MOB_ESP_MAX_RANGE)
        } else {
            MOB_ESP_DEFAULT_RANGE
        }
    }

    pub fn clamp_line_width(v: f64) -> f32 {
        if v.is_finite() {
            v.clamp(MOB_ESP_MIN_LINE_WIDTH, MOB_ESP_MAX_LINE_WIDTH) as f32
        } else {
            MOB_ESP_DEFAULT_LINE_WIDTH
        }
    }

    pub fn clamp_fill_alpha(v: f64) -> f32 {
        if v.is_finite() {
            v.clamp(MOB_ESP_MIN_FILL_ALPHA, MOB_ESP_MAX_FILL_ALPHA) as f32
        } else {
            MOB_ESP_DEFAULT_FILL_ALPHA
        }
    }

    pub fn includes(self, cat: MobCategory) -> bool {
        match cat {
            MobCategory::Boss => self.show_bosses,
            MobCategory::Hostile => self.show_hostile,
            MobCategory::Passive => self.show_passive,
            MobCategory::Item => self.show_items,
        }
    }

    pub fn color_for(self, cat: MobCategory) -> u32 {
        match cat {
            MobCategory::Boss => self.boss_color & 0x00FF_FFFF,
            MobCategory::Hostile => self.hostile_color & 0x00FF_FFFF,
            MobCategory::Passive => self.passive_color & 0x00FF_FFFF,
            MobCategory::Item => self.item_color & 0x00FF_FFFF,
        }
    }
}

/// Classifies a Minecraft entity identifier (`minecraft:...`) into a Mob ESP category.
/// Returns `None` for players (handled by Player ESP), projectiles, particles, and non-mob props.
pub fn classify_entity_kind(kind_id: &str) -> Option<MobCategory> {
    let name = kind_id.strip_prefix("minecraft:").unwrap_or(kind_id);
    match name {
        // Players and non-mob utility entities are excluded
        "player"
        | "armor_stand"
        | "item_frame"
        | "glow_item_frame"
        | "painting"
        | "leash_knot"
        | "marker"
        | "interaction"
        | "block_display"
        | "item_display"
        | "text_display"
        | "area_effect_cloud"
        | "experience_orb"
        | "falling_block"
        | "tnt"
        | "arrow"
        | "spectral_arrow"
        | "trident"
        | "snowball"
        | "egg"
        | "ender_pearl"
        | "eye_of_ender"
        | "experience_bottle"
        | "potion"
        | "splash_potion"
        | "lingering_potion"
        | "fireball"
        | "small_fireball"
        | "dragon_fireball"
        | "wither_skull"
        | "shulker_bullet"
        | "llama_spit"
        | "wind_charge"
        | "breeze_wind_charge"
        | "firework_rocket"
        | "fishing_bobber"
        | "lightning_bolt"
        | "evoker_fangs"
        | "end_crystal"
        | "minecart"
        | "chest_minecart"
        | "furnace_minecart"
        | "tnt_minecart"
        | "hopper_minecart"
        | "spawner_minecart"
        | "command_block_minecart" => None,
        // Boats / rafts
        n if n.ends_with("_boat") || n.ends_with("_chest_boat") || n.ends_with("_raft") => None,
        // Dropped items
        "item" => Some(MobCategory::Item),
        // Bosses & mini-bosses
        "ender_dragon" | "wither" | "warden" | "elder_guardian" => Some(MobCategory::Boss),
        // Hostile & neutral-aggressive monsters
        "blaze"
        | "bogged"
        | "breeze"
        | "cave_spider"
        | "creaking"
        | "creeper"
        | "drowned"
        | "enderman"
        | "endermite"
        | "evoker"
        | "ghast"
        | "giant"
        | "guardian"
        | "hoglin"
        | "husk"
        | "illusioner"
        | "magma_cube"
        | "phantom"
        | "piglin"
        | "piglin_brute"
        | "pillager"
        | "ravager"
        | "shulker"
        | "silverfish"
        | "skeleton"
        | "slime"
        | "spider"
        | "stray"
        | "vex"
        | "vindicator"
        | "witch"
        | "wither_skeleton"
        | "zoglin"
        | "zombie"
        | "zombie_villager"
        | "zombified_piglin" => Some(MobCategory::Hostile),
        // Passive / friendly mobs & villagers
        "allay"
        | "armadillo"
        | "axolotl"
        | "bat"
        | "bee"
        | "camel"
        | "cat"
        | "chicken"
        | "cod"
        | "copper_golem"
        | "cow"
        | "dolphin"
        | "donkey"
        | "fox"
        | "frog"
        | "glow_squid"
        | "goat"
        | "happy_ghast"
        | "horse"
        | "iron_golem"
        | "llama"
        | "mooshroom"
        | "mule"
        | "ocelot"
        | "panda"
        | "parrot"
        | "pig"
        | "polar_bear"
        | "pufferfish"
        | "rabbit"
        | "salmon"
        | "sheep"
        | "skeleton_horse"
        | "sniffer"
        | "snow_golem"
        | "squid"
        | "strider"
        | "tadpole"
        | "trader_llama"
        | "tropical_fish"
        | "turtle"
        | "villager"
        | "wandering_trader"
        | "wolf"
        | "zombie_horse" => Some(MobCategory::Passive),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_bosses_hostiles_passives_items_and_ignores_players() {
        assert_eq!(classify_entity_kind("minecraft:player"), None);
        assert_eq!(classify_entity_kind("minecraft:oak_boat"), None);
        assert_eq!(classify_entity_kind("minecraft:arrow"), None);
        assert_eq!(classify_entity_kind("minecraft:warden"), Some(MobCategory::Boss));
        assert_eq!(classify_entity_kind("minecraft:ender_dragon"), Some(MobCategory::Boss));
        assert_eq!(classify_entity_kind("minecraft:creeper"), Some(MobCategory::Hostile));
        assert_eq!(classify_entity_kind("minecraft:creaking"), Some(MobCategory::Hostile));
        assert_eq!(classify_entity_kind("minecraft:villager"), Some(MobCategory::Passive));
        assert_eq!(classify_entity_kind("minecraft:cow"), Some(MobCategory::Passive));
        assert_eq!(classify_entity_kind("minecraft:item"), Some(MobCategory::Item));
    }

    #[test]
    fn settings_filtering_and_clamping() {
        let cfg = MobEspSettings::default();
        assert!(cfg.includes(MobCategory::Boss));
        assert!(cfg.includes(MobCategory::Hostile));
        assert!(!cfg.includes(MobCategory::Passive));
        assert!(!cfg.includes(MobCategory::Item));
        assert_eq!(MobEspSettings::clamp_range(999.0), MOB_ESP_MAX_RANGE);
        assert_eq!(MobEspSettings::clamp_range(-5.0), MOB_ESP_MIN_RANGE);
    }
}
