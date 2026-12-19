//! Block ESP — configurable 3D block highlighter for spawners, chests/storage, End/Nether portals,
//! Sculk/Ancient City blocks, rare/special blocks, and optional valuable ores.
//!
//! Pure-Rust classification, per-chunk incremental cache, distance filtering, and tests.

use std::collections::{HashMap, HashSet};

pub const BLOCK_ESP_MIN_RANGE: f64 = 16.0;
pub const BLOCK_ESP_MAX_RANGE: f64 = 256.0;
pub const BLOCK_ESP_RANGE_STEP: f64 = 8.0;
pub const BLOCK_ESP_DEFAULT_RANGE: f64 = 96.0;

pub const BLOCK_ESP_MIN_LINE_WIDTH: f64 = 0.5;
pub const BLOCK_ESP_MAX_LINE_WIDTH: f64 = 6.0;
pub const BLOCK_ESP_LINE_WIDTH_STEP: f64 = 0.5;
pub const BLOCK_ESP_DEFAULT_LINE_WIDTH: f64 = 1.0;

pub const BLOCK_ESP_MIN_FILL_ALPHA: f64 = 0.0;
pub const BLOCK_ESP_MAX_FILL_ALPHA: f64 = 0.80;
pub const BLOCK_ESP_FILL_ALPHA_STEP: f64 = 0.05;
pub const BLOCK_ESP_DEFAULT_FILL_ALPHA: f64 = 0.20;

/// Default 24-bit RGB highlight colors per category.
pub const BLOCK_ESP_DEFAULT_SPAWNER_COLOR: u32 = 0x00FF_5555; // Coral red
pub const BLOCK_ESP_DEFAULT_CHEST_COLOR: u32 = 0x00FF_AA00; // Gold / orange
pub const BLOCK_ESP_DEFAULT_PORTAL_COLOR: u32 = 0x00D9_46EF; // Purple / magenta
pub const BLOCK_ESP_DEFAULT_SCULK_COLOR: u32 = 0x0000_F5FF; // Bright aqua
pub const BLOCK_ESP_DEFAULT_SPECIAL_COLOR: u32 = 0x0022_C55E; // Emerald green
pub const BLOCK_ESP_DEFAULT_ORE_COLOR: u32 = 0x0038_BDF8; // Sky blue

/// Compact `u8` tags stored in the mixin's `BlockStateId -> u8` lookup table.
pub const TAG_NONE: u8 = 0;
pub const TAG_SPAWNER: u8 = 1;
pub const TAG_CHEST: u8 = 2;
pub const TAG_PORTAL: u8 = 3;
pub const TAG_SCULK: u8 = 4;
pub const TAG_SPECIAL: u8 = 5;
pub const TAG_ORE: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlockCategory {
    Spawner,
    Portal,
    Sculk,
    Chest,
    Special,
    Ore,
}

impl BlockCategory {
    pub fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            TAG_SPAWNER => Some(Self::Spawner),
            TAG_CHEST => Some(Self::Chest),
            TAG_PORTAL => Some(Self::Portal),
            TAG_SCULK => Some(Self::Sculk),
            TAG_SPECIAL => Some(Self::Special),
            TAG_ORE => Some(Self::Ore),
            _ => None,
        }
    }
}

/// Classifies a block registry id (e.g. `"minecraft:spawner"`) into its Block ESP tag.
pub fn classify_block_name(block_name: &str) -> u8 {
    let path = block_name.strip_prefix("minecraft:").unwrap_or(block_name);

    if matches!(path, "spawner" | "trial_spawner" | "vault") {
        return TAG_SPAWNER;
    }

    if path == "shulker_box"
        || path.ends_with("_shulker_box")
        || matches!(
            path,
            "chest" | "trapped_chest" | "ender_chest" | "barrel" | "decorated_pot"
        )
    {
        return TAG_CHEST;
    }

    if matches!(
        path,
        "end_portal_frame" | "end_portal" | "end_gateway" | "nether_portal"
    ) {
        return TAG_PORTAL;
    }

    if matches!(
        path,
        "sculk_shrieker" | "sculk_catalyst" | "calibrated_sculk_sensor" | "reinforced_deepslate"
    ) {
        return TAG_SCULK;
    }

    if matches!(
        path,
        "beacon"
            | "conduit"
            | "enchanting_table"
            | "lodestone"
            | "respawn_anchor"
            | "dragon_egg"
            | "budding_amethyst"
            | "creaking_heart"
            | "suspicious_sand"
            | "suspicious_gravel"
            | "bell"
            | "anvil"
            | "chipped_anvil"
            | "damaged_anvil"
    ) {
        return TAG_SPECIAL;
    }

    if matches!(
        path,
        "diamond_ore"
            | "deepslate_diamond_ore"
            | "emerald_ore"
            | "deepslate_emerald_ore"
            | "ancient_debris"
            | "gilded_blackstone"
    ) {
        return TAG_ORE;
    }

    TAG_NONE
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockEspSettings {
    pub enabled: bool,
    pub show_spawners: bool,
    pub show_chests: bool,
    pub show_portals: bool,
    pub show_sculk: bool,
    pub show_special: bool,
    pub show_ores: bool,
    pub show_box: bool,
    pub show_fill: bool,
    pub show_tracers: bool,
    pub through_walls: bool,
    pub range: f64,
    pub line_width: f32,
    pub fill_alpha: f32,
    pub spawner_color: u32,
    pub chest_color: u32,
    pub portal_color: u32,
    pub sculk_color: u32,
    pub special_color: u32,
    pub ore_color: u32,
}

impl Default for BlockEspSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            show_spawners: true,
            show_chests: true,
            show_portals: true,
            show_sculk: true,
            show_special: true,
            show_ores: false,
            show_box: true,
            show_fill: true,
            show_tracers: false,
            through_walls: true,
            range: BLOCK_ESP_DEFAULT_RANGE,
            line_width: BLOCK_ESP_DEFAULT_LINE_WIDTH as f32,
            fill_alpha: BLOCK_ESP_DEFAULT_FILL_ALPHA as f32,
            spawner_color: BLOCK_ESP_DEFAULT_SPAWNER_COLOR,
            chest_color: BLOCK_ESP_DEFAULT_CHEST_COLOR,
            portal_color: BLOCK_ESP_DEFAULT_PORTAL_COLOR,
            sculk_color: BLOCK_ESP_DEFAULT_SCULK_COLOR,
            special_color: BLOCK_ESP_DEFAULT_SPECIAL_COLOR,
            ore_color: BLOCK_ESP_DEFAULT_ORE_COLOR,
        }
    }
}

impl BlockEspSettings {
    pub fn clamp_range(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(BLOCK_ESP_MIN_RANGE, BLOCK_ESP_MAX_RANGE)
        } else {
            BLOCK_ESP_DEFAULT_RANGE
        }
    }

    pub fn clamp_line_width(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(BLOCK_ESP_MIN_LINE_WIDTH, BLOCK_ESP_MAX_LINE_WIDTH) as f32
        } else {
            BLOCK_ESP_DEFAULT_LINE_WIDTH as f32
        }
    }

    pub fn clamp_fill_alpha(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(BLOCK_ESP_MIN_FILL_ALPHA, BLOCK_ESP_MAX_FILL_ALPHA) as f32
        } else {
            BLOCK_ESP_DEFAULT_FILL_ALPHA as f32
        }
    }

    pub fn shows(self, cat: BlockCategory) -> bool {
        match cat {
            BlockCategory::Spawner => self.show_spawners,
            BlockCategory::Chest => self.show_chests,
            BlockCategory::Portal => self.show_portals,
            BlockCategory::Sculk => self.show_sculk,
            BlockCategory::Special => self.show_special,
            BlockCategory::Ore => self.show_ores,
        }
    }

    pub fn color_for(self, cat: BlockCategory) -> u32 {
        match cat {
            BlockCategory::Spawner => self.spawner_color & 0x00FF_FFFF,
            BlockCategory::Chest => self.chest_color & 0x00FF_FFFF,
            BlockCategory::Portal => self.portal_color & 0x00FF_FFFF,
            BlockCategory::Sculk => self.sculk_color & 0x00FF_FFFF,
            BlockCategory::Special => self.special_color & 0x00FF_FFFF,
            BlockCategory::Ore => self.ore_color & 0x00FF_FFFF,
        }
    }

    pub fn any_category_enabled(self) -> bool {
        self.show_spawners
            || self.show_chests
            || self.show_portals
            || self.show_sculk
            || self.show_special
            || self.show_ores
    }
}

#[derive(Clone, Debug)]
pub struct ChunkBlockEspScan {
    pub chunk: (i32, i32),
    pub stamp: usize,
    pub blocks: Vec<([i32; 3], u8)>,
}

#[derive(Clone, Debug, Default)]
pub struct BlockEspBatch {
    pub dimension: String,
    /// All currently loaded chunk coordinates so unloaded chunks are pruned cleanly.
    pub loaded_chunks: Vec<(i32, i32)>,
    /// Newly loaded or modified chunks rescanned in this pass.
    pub scanned_chunks: Vec<ChunkBlockEspScan>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockEspTarget {
    pub pos: [i32; 3],
    pub category: BlockCategory,
    pub dist_sq: f64,
}

#[derive(Default, Debug)]
pub struct BlockEspTracker {
    dimension: String,
    chunk_stamps: HashMap<(i32, i32), usize>,
    chunk_blocks: HashMap<(i32, i32), Vec<([i32; 3], BlockCategory)>>,
}

impl BlockEspTracker {
    pub fn reset(&mut self) {
        self.dimension.clear();
        self.chunk_stamps.clear();
        self.chunk_blocks.clear();
    }

    pub fn clear(&mut self) {
        self.chunk_stamps.clear();
        self.chunk_blocks.clear();
    }

    pub fn chunk_stamps(&self) -> HashMap<(i32, i32), usize> {
        self.chunk_stamps.clone()
    }

    pub fn tracked_count(&self, settings: BlockEspSettings) -> usize {
        self.chunk_blocks
            .values()
            .flat_map(|v| v.iter())
            .filter(|(_, cat)| settings.shows(*cat))
            .count()
    }

    pub fn apply_batch(&mut self, batch: BlockEspBatch) {
        if self.dimension.is_empty() {
            self.dimension = batch.dimension;
        } else if self.dimension != batch.dimension {
            self.clear();
            self.dimension = batch.dimension;
        }

        if !batch.loaded_chunks.is_empty() {
            let loaded: HashSet<(i32, i32)> = batch.loaded_chunks.into_iter().collect();
            self.chunk_stamps.retain(|k, _| loaded.contains(k));
            self.chunk_blocks.retain(|k, _| loaded.contains(k));
        }

        for scan in batch.scanned_chunks {
            self.chunk_stamps.insert(scan.chunk, scan.stamp);
            let entries: Vec<([i32; 3], BlockCategory)> = scan
                .blocks
                .into_iter()
                .filter_map(|(pos, tag)| BlockCategory::from_tag(tag).map(|cat| (pos, cat)))
                .collect();
            if entries.is_empty() {
                self.chunk_blocks.remove(&scan.chunk);
            } else {
                self.chunk_blocks.insert(scan.chunk, entries);
            }
        }
    }

    /// Returns visible Block ESP targets within `settings.range`, sorted nearest-first and capped
    /// at `max_targets` so draw budgets stay smooth even in dense areas.
    pub fn visible_targets(
        &self,
        settings: BlockEspSettings,
        origin: [f64; 3],
        max_targets: usize,
    ) -> Vec<BlockEspTarget> {
        if !settings.enabled
            || max_targets == 0
            || !settings.any_category_enabled()
            || (!settings.show_box && !settings.show_fill && !settings.show_tracers)
        {
            return Vec::new();
        }
        let range = BlockEspSettings::clamp_range(settings.range);
        let range_sq = range * range;
        let mut out = Vec::new();

        for blocks in self.chunk_blocks.values() {
            for &(pos, category) in blocks {
                if !settings.shows(category) {
                    continue;
                }
                let dx = f64::from(pos[0]) + 0.5 - origin[0];
                let dy = f64::from(pos[1]) + 0.5 - origin[1];
                let dz = f64::from(pos[2]) + 0.5 - origin[2];
                let dist_sq = dx * dx + dy * dy + dz * dz;
                if dist_sq <= range_sq {
                    out.push(BlockEspTarget {
                        pos,
                        category,
                        dist_sq,
                    });
                }
            }
        }

        out.sort_by(|a, b| {
            a.dist_sq
                .partial_cmp(&b.dist_sq)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out.truncate(max_targets);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_spawners_chests_portals_sculk_special_and_ores() {
        assert_eq!(classify_block_name("minecraft:spawner"), TAG_SPAWNER);
        assert_eq!(classify_block_name("minecraft:trial_spawner"), TAG_SPAWNER);
        assert_eq!(classify_block_name("minecraft:vault"), TAG_SPAWNER);

        assert_eq!(classify_block_name("minecraft:chest"), TAG_CHEST);
        assert_eq!(classify_block_name("minecraft:ender_chest"), TAG_CHEST);
        assert_eq!(classify_block_name("minecraft:barrel"), TAG_CHEST);
        assert_eq!(classify_block_name("minecraft:purple_shulker_box"), TAG_CHEST);

        assert_eq!(classify_block_name("minecraft:end_portal_frame"), TAG_PORTAL);
        assert_eq!(classify_block_name("minecraft:end_portal"), TAG_PORTAL);
        assert_eq!(classify_block_name("minecraft:nether_portal"), TAG_PORTAL);

        assert_eq!(classify_block_name("minecraft:sculk_shrieker"), TAG_SCULK);
        assert_eq!(classify_block_name("minecraft:reinforced_deepslate"), TAG_SCULK);

        assert_eq!(classify_block_name("minecraft:beacon"), TAG_SPECIAL);
        assert_eq!(classify_block_name("minecraft:budding_amethyst"), TAG_SPECIAL);
        assert_eq!(classify_block_name("minecraft:suspicious_sand"), TAG_SPECIAL);

        assert_eq!(classify_block_name("minecraft:diamond_ore"), TAG_ORE);
        assert_eq!(classify_block_name("minecraft:ancient_debris"), TAG_ORE);

        assert_eq!(classify_block_name("minecraft:stone"), TAG_NONE);
        assert_eq!(classify_block_name("minecraft:dirt"), TAG_NONE);
    }

    #[test]
    fn tracker_filters_sorts_prunes_unloaded_chunks_and_resets_on_dimension_change() {
        let mut tracker = BlockEspTracker::default();
        tracker.apply_batch(BlockEspBatch {
            dimension: "minecraft:overworld".to_owned(),
            loaded_chunks: vec![(0, 0), (1, 0)],
            scanned_chunks: vec![
                ChunkBlockEspScan {
                    chunk: (0, 0),
                    stamp: 10,
                    blocks: vec![
                        ([5, 64, 0], TAG_CHEST),
                        ([2, 64, 0], TAG_SPAWNER),
                        ([3, 64, 0], TAG_ORE),
                    ],
                },
                ChunkBlockEspScan {
                    chunk: (1, 0),
                    stamp: 20,
                    blocks: vec![([20, 64, 0], TAG_PORTAL)],
                },
            ],
        });

        let mut cfg = BlockEspSettings {
            enabled: true,
            range: 64.0,
            ..BlockEspSettings::default()
        };
        // Default: ores OFF -> 3 targets sorted nearest-first: spawner (2), chest (5), portal (20)
        let vis = tracker.visible_targets(cfg, [0.0, 64.0, 0.0], 64);
        assert_eq!(vis.len(), 3);
        assert_eq!(vis[0].category, BlockCategory::Spawner);
        assert_eq!(vis[1].category, BlockCategory::Chest);
        assert_eq!(vis[2].category, BlockCategory::Portal);

        // Enabling ores adds the ore at X=3 between spawner and chest
        cfg.show_ores = true;
        let vis_ores = tracker.visible_targets(cfg, [0.0, 64.0, 0.0], 64);
        assert_eq!(vis_ores.len(), 4);
        assert_eq!(vis_ores[1].category, BlockCategory::Ore);

        // Unloading chunk (1, 0) prunes the portal cleanly
        tracker.apply_batch(BlockEspBatch {
            dimension: "minecraft:overworld".to_owned(),
            loaded_chunks: vec![(0, 0)],
            scanned_chunks: vec![],
        });
        assert_eq!(tracker.visible_targets(cfg, [0.0, 64.0, 0.0], 64).len(), 3);

        // Dimension change clears everything
        tracker.apply_batch(BlockEspBatch {
            dimension: "minecraft:the_nether".to_owned(),
            loaded_chunks: vec![],
            scanned_chunks: vec![],
        });
        assert_eq!(tracker.tracked_count(cfg), 0);
    }

    #[test]
    fn clamping_handles_out_of_range_and_non_finite_values() {
        assert_eq!(BlockEspSettings::clamp_range(f64::NAN), BLOCK_ESP_DEFAULT_RANGE);
        assert_eq!(BlockEspSettings::clamp_range(999.0), BLOCK_ESP_MAX_RANGE);
        assert_eq!(BlockEspSettings::clamp_range(1.0), BLOCK_ESP_MIN_RANGE);
        assert_eq!(BlockEspSettings::clamp_line_width(99.0), BLOCK_ESP_MAX_LINE_WIDTH as f32);
        assert_eq!(BlockEspSettings::clamp_fill_alpha(5.0), BLOCK_ESP_MAX_FILL_ALPHA as f32);
    }
}
