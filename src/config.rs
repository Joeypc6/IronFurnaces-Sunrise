//! `Config`: the Java mod's options, in `config/ironfurnaces-common.toml` (NeoForge's COMMON file) with its sections, keys,
//! defaults and ranges. Read once; a missing file is written as Java's. The server's own file decides what its furnaces do.

use mod_api::*;
use std::collections::HashMap;
use std::sync::OnceLock;

const FILE: &str = "ironfurnaces-common.toml";

const RF: &str = " How much RF to generate per tick";
const TICKS: &str =
    " Number of ticks to complete one smelting operation.\n 200 ticks is what a regular furnace takes.";
const TIER: &str = " What tier this furnace should be.";
const MULT: &str =
    " Number of items that can be smelted at once. The regular furnace only smelts 1 item at once of course.";

/// One option of the Java mod's `Config` (NeoForge `ModConfigSpec`): its section, its dotted key, default, range and
/// comment, in the order `Config.<clinit>` defines them.
struct Opt {
    section: &'static str,
    key: &'static str,
    default: i32,
    min: i32,
    max: i32,
    comment: &'static str,
    /// The `Default:` line of the Java comment, when it isn't the default itself (Java's text, kept as written).
    shown: Option<&'static str>,
}

const fn o(section: &'static str, key: &'static str, default: i32, min: i32, max: i32, comment: &'static str) -> Opt {
    Opt { section, key, default, min, max, comment, shown: None }
}

const fn s(
    section: &'static str,
    key: &'static str,
    default: i32,
    min: i32,
    max: i32,
    comment: &'static str,
    shown: &'static str,
) -> Opt {
    Opt { section, key, default, min, max, comment, shown: Some(shown) }
}

const F: &str = "furnaces";
const M: &str = "modded_furnaces";
const MAX: i32 = i32::MAX;

/// `Config.setupFurnacesConfig`, `setupGenerationConfig`, `setupModdedFurnacesConfig` and the misc option. The Diamond
/// and Emerald tiers default to 2 although Java's comment says 1: the value is what the Java mod uses.
const OPTS: &[Opt] = &[
    s(F, "energy.tier_0", 80000, 4000, MAX, " How much energy can be stored in tier 0 furnaces.", "80 000"),
    s(F, "energy.tier_1", 200000, 4000, MAX, " How much energy can be stored in tier 1 furnaces.", "200 000"),
    s(F, "energy.tier_2", 1000000, 4000, MAX, " How much energy can be stored in tier 2 furnaces.", "1 000 000"),
    o(F, "iron_furnace.tier", 0, 0, 2, TIER),
    o(F, "copper_furnace.tier", 0, 0, 2, TIER),
    o(F, "gold_furnace.tier", 1, 0, 2, TIER),
    s(F, "diamond_furnace.tier", 2, 0, 2, TIER, "1"),
    s(F, "emerald_furnace.tier", 2, 0, 2, TIER, "1"),
    o(F, "silver_furnace.tier", 1, 0, 2, TIER),
    o(F, "crystal_furnace.tier", 2, 0, 2, TIER),
    o(F, "obsidian_furnace.tier", 2, 0, 2, TIER),
    o(F, "netherite_furnace.tier", 2, 0, 2, TIER),
    o(F, "million_furnace.tier", 2, 0, 2, TIER),
    o(F, "iron_furnace.speed", 160, 2, 72000, TICKS),
    o(F, "gold_furnace.speed", 120, 2, 72000, TICKS),
    o(F, "diamond_furnace.speed", 80, 2, 72000, TICKS),
    o(F, "emerald_furnace.speed", 40, 2, 72000, TICKS),
    o(F, "obsidian_furnace.speed", 20, 2, 72000, TICKS),
    o(F, "crystal_furnace.speed", 40, 2, 72000, TICKS),
    o(F, "netherite_furnace.speed", 5, 2, 72000, TICKS),
    o(F, "copper_furnace.speed", 180, 2, 72000, TICKS),
    o(F, "silver_furnace.speed", 140, 2, 72000, TICKS),
    o(F, "rainbow_furnace.speed", 20, 2, 72000, TICKS),
    o(F, "rainbow_furnace.rainbow_generation", 50000, 1, 100000000, " How much power the Rainbow Furnace will generate."),
    s(
        F,
        "recipeMaxXPLevel.level",
        100,
        1,
        1000,
        " How many levels of experience that can be stored in recipes stored in the furnace, after the experience \
         stored in the recipe reaches this value (in levels) it will be voided.",
        "100 \n 100 levels is 30971 XP",
    ),
    o(F, "iron_furnace.generation", 40, 1, 100000, RF),
    o(F, "gold_furnace.generation", 160, 1, 100000, RF),
    o(F, "diamond_furnace.generation", 240, 1, 100000, RF),
    o(F, "emerald_furnace.generation", 320, 1, 100000, RF),
    o(F, "obsidian_furnace.generation", 500, 1, 100000, RF),
    o(F, "crystal_furnace.generation", 360, 1, 100000, RF),
    o(F, "netherite_furnace.generation", 1000, 1, 100000, RF),
    o(F, "rainbow_furnace.generation", 2000, 1, 100000, RF),
    o(F, "copper_furnace.generation", 40, 1, 100000, RF),
    o(F, "silver_furnace.generation", 100, 1, 100000, RF),
    o(M, "allthemodium_furnace.speed", 5, 1, 72000, TICKS),
    o(M, "vibranium_furnace.speed", 3, 1, 72000, TICKS),
    o(M, "unobtainium_furnace.speed", 1, 1, 72000, TICKS),
    o(M, "allthemodium_furnace.mult", 16, 1, 64, MULT),
    o(M, "vibranium_furnace.mult", 32, 1, 64, MULT),
    o(M, "unobtainium_furnace.mult", 64, 1, 64, MULT),
    o(M, "allthemodium_furnace.generation", 2000, 1, 100000, RF),
    o(M, "vibranium_furnace.generation", 3000, 1, 100000, RF),
    o(M, "unobtainium_furnace.generation", 5000, 1, 100000, RF),
    o(M, "allthemodium_furnace.tier", 2, 0, 2, TIER),
    o(M, "vibranium_furnace.tier", 2, 0, 2, TIER),
    o(M, "unobtainium_furnace.tier", 2, 0, 2, TIER),
];

/// `misc.lightupdates`, the one boolean (stored as 0 or 1).
const LIGHT_KEY: &str = "misc.lightupdates";
const LIGHT_COMMENT: &str =
    " Enable or disable light-updates, furances will no longer emit light, true = disable";

/// The file NeoForge writes for the Java mod's `COMMON` spec (`config/ironfurnaces-common.toml`): its sections
/// (`general`, `furnaces`, `modded_furnaces`, `misc`), each dotted key as a sub-table, each value with its comment,
/// default and range.
pub(crate) fn default_file() -> String {
    let mut out = String::from("#Settings\n[general]\n");
    for (section, title) in [(F, "Furnace Settings"), (M, "Modded Furnace Settings")] {
        out.push_str(&format!("\n#{title}\n[{section}]\n"));
        // Sub-tables in the order their first key was defined, as NightConfig keeps them.
        let mut tables: Vec<&str> = Vec::new();
        for opt in OPTS.iter().filter(|o| o.section == section) {
            let table = opt.key.split_once('.').map_or("", |(t, _)| t);
            if !tables.contains(&table) {
                tables.push(table);
            }
        }
        for table in tables {
            out.push_str(&format!("\n\t[{section}.{table}]\n"));
            for opt in OPTS.iter().filter(|o| o.section == section && o.key.starts_with(&format!("{table}."))) {
                let leaf = &opt.key[table.len() + 1..];
                let shown = opt.shown.map_or_else(|| opt.default.to_string(), str::to_owned);
                let comment = format!("{}\n Default: {shown}", opt.comment);
                for line in comment.lines() {
                    out.push_str(&format!("\t\t#{line}\n"));
                }
                if opt.max == MAX {
                    out.push_str(&format!("\t\t# Range: > {}\n", opt.min));
                } else {
                    out.push_str(&format!("\t\t# Range: {} ~ {}\n", opt.min, opt.max));
                }
                out.push_str(&format!("\t\t{leaf} = {}\n", opt.default));
            }
        }
    }
    out.push_str("\n#Misc\n[misc]\n\n\t[misc.misc]\n");
    out.push_str(&format!("\t\t#{LIGHT_COMMENT}\n\t\tlightupdates = false\n"));
    out
}

fn values(host: &dyn Host) -> &'static HashMap<String, i32> {
    static VALUES: OnceLock<HashMap<String, i32>> = OnceLock::new();
    VALUES.get_or_init(|| resolve(&parse(&read(host))))
}

/// The options from a parsed file: each key's value when it is in its range, else its default (NeoForge corrects an
/// out-of-range or missing value to the default).
pub(crate) fn resolve(file: &HashMap<String, i32>) -> HashMap<String, i32> {
    let mut out = HashMap::new();
    for opt in OPTS {
        let value = file
            .get(&format!("{}.{}", opt.section, opt.key))
            .copied()
            .filter(|v| (opt.min..=opt.max).contains(v))
            .unwrap_or(opt.default);
        out.insert(opt.key.to_owned(), value);
    }
    let light = file.get(&format!("misc.{LIGHT_KEY}")).copied().filter(|v| *v == 0 || *v == 1);
    out.insert(LIGHT_KEY.to_owned(), light.unwrap_or(0));
    out
}

fn read(host: &dyn Host) -> String {
    let path = host.config_dir().join(FILE);
    match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let text = default_file();
            let _ = std::fs::write(&path, &text);
            text
        }
    }
}

/// A TOML file's integer and boolean values by their full dotted path (`[a.b]` table plus `key`); other lines and
/// values are skipped.
pub(crate) fn parse(text: &str) -> HashMap<String, i32> {
    let mut out = HashMap::new();
    let mut table = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table = name.trim().trim_matches('"').to_owned();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.split('#').next().unwrap_or("").trim();
        let n = match v {
            "true" => 1,
            "false" => 0,
            _ => match v.parse() {
                Ok(n) => n,
                Err(_) => continue,
            },
        };
        let key = k.trim().trim_matches('"');
        let full = if table.is_empty() { key.to_owned() } else { format!("{table}.{key}") };
        out.insert(full, n);
    }
    out
}

pub(crate) fn cfg(host: &dyn Host, key: &str) -> i32 {
    values(host).get(key).copied().unwrap_or(0)
}

/// A furnace block's config name (the Rainbow Furnace's block is `million_furnace`).
pub(crate) fn name_of(block: &str) -> &str {
    let name = block.strip_prefix("ironfurnaces:").unwrap_or(block);
    if name == "million_furnace" {
        "rainbow_furnace"
    } else {
        name
    }
}

pub(crate) fn speed(host: &dyn Host, block: &str) -> i32 {
    cfg(host, &format!("{}.speed", name_of(block)))
}

/// Java's tier keys keep the Rainbow Furnace's block name (`million_furnace.tier`); its other keys say `rainbow_furnace`.
pub(crate) fn tier(host: &dyn Host, block: &str) -> i32 {
    let name = block.strip_prefix("ironfurnaces:").unwrap_or(block);
    cfg(host, &format!("{name}.tier"))
}

pub(crate) fn generation(host: &dyn Host, block: &str) -> i32 {
    cfg(host, &format!("{}.generation", name_of(block)))
}

/// getCapacityFromTier.
pub(crate) fn capacity(host: &dyn Host, block: &str) -> i32 {
    match tier(host, block) {
        1 => cfg(host, "energy.tier_1"),
        2 => cfg(host, "energy.tier_2"),
        _ => cfg(host, "energy.tier_0"),
    }
}

/// How many a furnace smelts at once: the Rainbow's 64, the mult of Allthemodium, Vibranium and Unobtainium.
pub(crate) fn smelt_mult(host: &dyn Host, block: &str) -> i32 {
    match block {
        "ironfurnaces:million_furnace" => 64,
        "ironfurnaces:allthemodium_furnace"
        | "ironfurnaces:vibranium_furnace"
        | "ironfurnaces:unobtainium_furnace" => {
            cfg(host, &format!("{}.mult", name_of(block))).clamp(1, 64)
        }
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_parse() {
        let v = resolve(&parse(&default_file()));
        assert_eq!(v["iron_furnace.speed"], 160);
        assert_eq!(v["misc.lightupdates"], 0);
        assert_eq!(v["unobtainium_furnace.tier"], 2);
        assert_eq!(v["diamond_furnace.tier"], 2);
        assert_eq!(v["emerald_furnace.tier"], 2);
        assert_eq!(v["gold_furnace.tier"], 1);
        assert_eq!(v["million_furnace.tier"], 2);
        assert_eq!(v["energy.tier_2"], 1_000_000);
        assert_eq!(v.len(), OPTS.len() + 1);
    }

    #[test]
    fn java_file_values_and_ranges() {
        let file = "[furnaces]\n\t[furnaces.iron_furnace]\n\t\tspeed = 100\n\t[furnaces.gold_furnace]\n\t\tspeed = 1\n                    [modded_furnaces]\n\t[modded_furnaces.vibranium_furnace]\n\t\tmult = 8\n                    [misc]\n\t[misc.misc]\n\t\tlightupdates = true\n";
        let v = resolve(&parse(file));
        assert_eq!(v["iron_furnace.speed"], 100);
        // Below the range (2 ~ 72000): the default.
        assert_eq!(v["gold_furnace.speed"], 120);
        assert_eq!(v["vibranium_furnace.mult"], 8);
        assert_eq!(v["misc.lightupdates"], 1);
    }
}
