//! VIking: the run on a small card without DXR (GeForce GTX 16 and older, 4 GB).
//!
//! The title traces rays with inline ray queries, and a driver without DXR refuses every
//! pipeline that declares one. With `LARP_RAY_QUERIES=miss` the translator makes every ray-query
//! site a miss and the replacement shaders that trace are swapped for their miss builds
//! (`larp_shader::ray_queries_miss_active`, `larp_gpu` `shader_replace`), so those pipelines
//! are made and the title's ray-traced work sees open sky.
//!
//! The mode is read once, by the first translation and by the replacement shaders' folder,
//! so it is decided before either ([`decide`]): when `LARP_RAY_QUERIES` is unset, a child
//! process of this executable ([`PROBE`]) makes the shader preparation's device on the adapter
//! the run would pick and prints its DXR tier. In a child so the title's process makes no
//! device before the title's own (NVIDIA's set-up must come first, `larp_gpu::host`).

use std::process::Command;
use std::sync::OnceLock;

/// The hidden command a child runs to report the DXR tier.
pub(crate) const PROBE: &str = "probe-dxr";

/// The line [`probe`] prints: `dxr-tier <D3D12_RAYTRACING_TIER> <dedicated MB> <adapter name>`.
const LINE: &str = "dxr-tier ";

/// What a run does with ray queries, from `LARP_RAY_QUERIES` and the tier a probe gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Trace on the card (DXR tier 1.0 or later, or the probe failed).
    Hardware,
    /// Every query a miss (no DXR).
    Miss,
}

/// `D3D12_RAYTRACING_TIER_1_1`: the first tier with inline ray queries.
const TIER_1_1: i32 = 11;

/// The mode for a `LARP_RAY_QUERIES` value (`None`: unset or empty) and a probed tier
/// (`None`: the probe gave none). A card below tier 1.1 gets [`Mode::Miss`] by itself: inline
/// ray queries need 1.1, so its driver refuses them (tier 1.0 is the driver's emulation of
/// ray-tracing pipelines on GTX 10 and 16 cards with 6 GB, without queries).
pub(crate) fn mode(value: Option<&str>, tier: Option<i32>) -> Mode {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) if larp_shader::ray_queries_miss(Some(v)) => Mode::Miss,
        Some(_) => Mode::Hardware,
        None if tier.is_some_and(|t| t < TIER_1_1) => Mode::Miss,
        None => Mode::Hardware,
    }
}

/// Below this much memory of its own a card runs as a Series S by default: the console with
/// the smaller memory, resolution and streaming pool (`vram-model.json`: Series S needs about
/// 5.7 GB at its base, Series X 6.1 GB and more).
pub(crate) const SERIES_S_UNDER_MB: u64 = 6 * 1024;

/// Whether a card with `vram_mb` of its own runs as a Series S when no console was asked for.
pub(crate) fn series_s_by_default(vram_mb: Option<u64>) -> bool {
    vram_mb.is_some_and(|mb| mb > 0 && mb < SERIES_S_UNDER_MB)
}

/// What the probe found: the card the run will use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Card {
    /// `D3D12_RAYTRACING_TIER`: 0 none, 10 tier 1.0, 11 tier 1.1.
    pub(crate) tier: i32,
    /// Its own (dedicated) memory, in MB.
    pub(crate) vram_mb: u64,
    pub(crate) name: String,
}

/// The card in a probe's output, if it printed its line (`dxr-tier <tier> <MB> <name>`).
pub(crate) fn parse(stdout: &str) -> Option<Card> {
    stdout.lines().find_map(|line| {
        let mut words = line.strip_prefix(LINE)?.splitn(3, ' ');
        let tier = words.next()?.trim().parse().ok()?;
        let vram_mb = words.next()?.trim().parse().ok()?;
        let name = words.next().unwrap_or("").trim().to_owned();
        Some(Card { tier, vram_mb, name })
    })
}

/// `viking probe-dxr`: prints [`LINE`] with the tier, memory in MB and adapter name, or fails.
pub(crate) fn probe() -> anyhow::Result<()> {
    let (tier, vram, name) = larp_gpu::probe_raytracing_tier().map_err(anyhow::Error::msg)?;
    println!("{LINE}{tier} {} {name}", vram >> 20);
    Ok(())
}

/// The card the run will use, probed once in a child process (it also decides the console
/// when none was asked for, `main::console_for`); `None` when the probe failed (logged).
pub(crate) fn card() -> Option<&'static Card> {
    static CARD: OnceLock<Option<Card>> = OnceLock::new();
    CARD.get_or_init(|| {
        let probed = std::env::current_exe()
            .map_err(|e| e.to_string())
            .and_then(|exe| Command::new(exe).arg(PROBE).output().map_err(|e| e.to_string()))
            .and_then(|out| {
                parse(&String::from_utf8_lossy(&out.stdout))
                    .ok_or_else(|| format!("no card ({}): {}", out.status, String::from_utf8_lossy(&out.stderr).trim()))
            });
        match probed {
            Ok(card) => {
                tracing::info!(adapter = card.name, dxr = format_args!("{}.{}", card.tier / 10, card.tier % 10),
                    vram_mb = card.vram_mb, "the card");
                Some(card)
            }
            Err(why) => {
                tracing::warn!(%why, "the card probe failed: ray queries trace and the console stays Series X");
                None
            }
        }
    })
    .as_ref()
}

/// Sets `LARP_RAY_QUERIES=miss` for this process when it is unset and the card has no DXR.
/// Call before the first translation and before the replacement shaders' folder is read.
pub(crate) fn decide() {
    let value = std::env::var("LARP_RAY_QUERIES").ok();
    if let Some(v) = value.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        if !v.eq_ignore_ascii_case("hardware") && !larp_shader::ray_queries_miss(Some(v)) {
            tracing::warn!(value = v, "LARP_RAY_QUERIES: expected hardware or miss; tracing on the card");
        }
        tracing::info!(mode = ?mode(Some(v), None), "ray queries: as LARP_RAY_QUERIES says");
        return;
    }
    if mode(None, card().map(|c| c.tier)) == Mode::Miss {
        // SAFETY: before the run starts its own threads that read the environment; Windows'
        // environment calls are serialized by the system.
        unsafe { std::env::set_var("LARP_RAY_QUERIES", "miss") };
        tracing::warn!(
            "ray queries: this card has no inline ray queries (DXR tier 1.1). Every ray query is a miss \
             (LARP_RAY_QUERIES=miss): ray-traced shadows, reflections and indirect light see open sky. \
             Set LARP_RAY_QUERIES=hardware to refuse"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Card, Mode, mode, parse, series_s_by_default};

    #[test]
    fn a_card_below_tier_1_1_misses_by_itself() {
        assert_eq!(mode(None, Some(0)), Mode::Miss);
        assert_eq!(mode(None, Some(10)), Mode::Miss);
        assert_eq!(mode(None, Some(11)), Mode::Hardware);
        assert_eq!(mode(None, None), Mode::Hardware);
        assert_eq!(mode(Some(""), Some(0)), Mode::Miss);
    }

    #[test]
    fn the_setting_wins_over_the_probe() {
        assert_eq!(mode(Some("hardware"), Some(0)), Mode::Hardware);
        assert_eq!(mode(Some("miss"), Some(11)), Mode::Miss);
        assert_eq!(mode(Some(" MISS "), None), Mode::Miss);
        assert_eq!(mode(Some("other"), Some(0)), Mode::Hardware);
    }

    #[test]
    fn the_probe_line_is_found_among_others() {
        let out = "log line\ndxr-tier 0 3935 NVIDIA GeForce GTX 1650 Ti\n";
        let card = Card { tier: 0, vram_mb: 3935, name: "NVIDIA GeForce GTX 1650 Ti".to_owned() };
        assert_eq!(parse(out), Some(card));
        assert_eq!(parse("dxr-tier 11 8192").map(|c| (c.tier, c.vram_mb)), Some((11, 8192)));
        assert_eq!(parse("dxr-tier 11"), None);
        assert_eq!(parse("dxr-tier x 1 name"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn small_cards_run_as_series_s() {
        assert!(series_s_by_default(Some(3935)));
        assert!(series_s_by_default(Some(6143)));
        assert!(!series_s_by_default(Some(6144)));
        assert!(!series_s_by_default(Some(0)));
        assert!(!series_s_by_default(None));
    }
}
