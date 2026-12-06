//! NEXUS graphics controls: selected upstream VIctory-Hydra engine.rs code.
//! Source: user-supplied VIctory-Hydra-main.zip, GPL-3.0-or-later.
//! Only five independent graphics settings; never applies to unknown images.
use crate::nexus_patch::{self, Patched, Site};

/// Shadow map resolution override requested via `DARNER_NEXUS_LOW_SHADOWS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowPreset {
    /// Custom micro-low (`512` px, `512x2048` 4-cascade atlas): 4x fewer shadow pixels for 8 GB GPUs.
    Micro512,
    /// Custom micro-low (`768` px, `768x3072` 4-cascade atlas): 1.78x fewer shadow pixels than 1024.
    Micro768,
    /// Tier 1 (`1280` px, `1280x5120` 4-cascade atlas): exact PS5 `low_shadows=1`.
    Low1280,
    /// Engine fallback (`1024` px, `1024x4096` 4-cascade atlas): smallest native size.
    UltraLow1024,
    /// Tier 0 (`1536` px).
    Med1536,
    /// Tier 2 (`2048` px).
    High2048,
}

impl ShadowPreset {
    pub fn parse(spec: &str) -> Option<Self> {
        match spec.trim().to_ascii_lowercase().as_str() {
            "" | "0" | "off" | "stock" => None,
            "512" | "micro" => Some(Self::Micro512),
            "768" => Some(Self::Micro768),
            "1" | "low" | "1280" => Some(Self::Low1280),
            "2" | "ultra" | "ultralow" | "1024" => Some(Self::UltraLow1024),
            "med" | "medium" | "1536" => Some(Self::Med1536),
            "high" | "2048" => Some(Self::High2048),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Micro512 => "512px (8 GB micro-low)",
            Self::Micro768 => "768px (8 GB low)",
            Self::Low1280 => "1280px (tier 1)",
            Self::UltraLow1024 => "1024px (ultra-low)",
            Self::Med1536 => "1536px (tier 0)",
            Self::High2048 => "2048px (tier 2)",
        }
    }
}

/// Reads `DARNER_NEXUS_LOW_SHADOWS`. `None` if unset, `0`, or unrecognized (logged).
pub fn asked_low_shadows() -> Option<ShadowPreset> {
    let spec = std::env::var("DARNER_NEXUS_LOW_SHADOWS").ok()?;
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("off") || trimmed.eq_ignore_ascii_case("stock") {
        return None;
    }
    let preset = ShadowPreset::parse(trimmed);
    if preset.is_none() {
        eprintln!("NEXUS: DARNER_NEXUS_LOW_SHADOWS={spec}: expected 0 (stock), 1/1280 (low), 2/1024 (ultra-low), 1536, or 2048");
    }
    preset
}

/// Reads `DARNER_NEXUS_LOW_VOLUMETRIC` (`1` = force 128 px / 7 mips).
pub fn asked_low_volumetric() -> bool {
    std::env::var("DARNER_NEXUS_LOW_VOLUMETRIC")
        .ok()
        .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "low" | "128"))
}

/// Parses `DARNER_NEXUS_LOD_SCALE` (`0.05..=1.0`, stock Series S = `0.50`, Series X = `0.75`).
pub fn parse_lod_scale(spec: &str) -> Option<f32> {
    let s = spec.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("stock") || s.eq_ignore_ascii_case("off") || s == "0" {
        return None;
    }
    match s.to_ascii_lowercase().as_str() {
        "low" => Some(0.25),
        "med" | "medium" => Some(0.35),
        "high" => Some(0.50),
        _ => s.parse::<f32>().ok().filter(|v| v.is_finite() && (0.05..=1.0).contains(v)),
    }
}

/// Reads `DARNER_NEXUS_LOD_SCALE` (`0.05..=1.0`, `low`/`med`/`high`, or `0`/`off`/`stock`).
pub fn asked_lod_scale() -> Option<f32> {
    let spec = std::env::var("DARNER_NEXUS_LOD_SCALE").ok()?;
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("off") || trimmed.eq_ignore_ascii_case("stock") {
        return None;
    }
    let val = parse_lod_scale(trimmed);
    if val.is_none() {
        eprintln!("NEXUS: DARNER_NEXUS_LOD_SCALE={spec}: expected 0/stock, low (0.25), med (0.35), or float 0.05..=1.0");
    }
    val
}

/// Parses `DARNER_NEXUS_SMALL_CULL` (`0.25..=16.0`, stock = `1.0`; higher culls tiny distant objects).
pub fn parse_small_cull(spec: &str) -> Option<f32> {
    let s = spec.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("stock") || s.eq_ignore_ascii_case("off") || s == "0" {
        return None;
    }
    match s.to_ascii_lowercase().as_str() {
        "med" | "medium" => Some(2.0),
        "high" | "perf" => Some(3.0),
        "max" | "ultra" => Some(4.5),
        _ => s.parse::<f32>().ok().filter(|v| v.is_finite() && (0.25..=16.0).contains(v)),
    }
}

/// Reads `DARNER_NEXUS_SMALL_CULL` (`0.25..=16.0`, `med`/`high`/`max`, or `0`/`off`/`stock`).
pub fn asked_small_cull() -> Option<f32> {
    let spec = std::env::var("DARNER_NEXUS_SMALL_CULL").ok()?;
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("off") || trimmed.eq_ignore_ascii_case("stock") {
        return None;
    }
    let val = parse_small_cull(trimmed);
    if val.is_none() {
        eprintln!("NEXUS: DARNER_NEXUS_SMALL_CULL={spec}: expected 0/stock, med (2.0), high (3.0), max (4.5), or float 0.25..=16.0");
    }
    val
}

/// Parses `DARNER_NEXUS_VEHICLE_LOD_BIAS` (`-2.0..=4.0`, stock = `0.0`).
pub fn parse_vehicle_lod_bias(spec: &str) -> Option<f32> {
    let s = spec.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("stock") || s.eq_ignore_ascii_case("off") || s == "0" {
        return None;
    }
    s.parse::<f32>().ok().filter(|v| v.is_finite() && (-2.0..=4.0).contains(v))
}

/// Reads `DARNER_NEXUS_VEHICLE_LOD_BIAS` (`-2.0..=4.0` or `0`/`off`/`stock`).
pub fn asked_vehicle_lod_bias() -> Option<f32> {
    let spec = std::env::var("DARNER_NEXUS_VEHICLE_LOD_BIAS").ok()?;
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("off") || trimmed.eq_ignore_ascii_case("stock") {
        return None;
    }
    let val = parse_vehicle_lod_bias(trimmed);
    if val.is_none() {
        eprintln!("NEXUS: DARNER_NEXUS_VEHICLE_LOD_BIAS={spec}: expected 0/stock or float -2.0..=4.0");
    }
    val
}

/// Verified image RVA of the `u32[4]` shadow map resolution table
/// `[1536, 1280, 2048, 4096]` in `game_scarlett_master.exe` `1.0.2.1`.
pub const SHADOW_TABLE_RVA: usize = 0x63deff8;

/// Verified image RVAs written by [`VOLUMETRIC_RES`]:
/// dirty flag (`+0x8554a74`), tier flag (`+0x8551640`), resolution (`+0x8551628`),
/// and mip count (`+0x855162c`).
pub const VOLUMETRIC_DIRTY_RVA: usize = 0x8554a74;
pub const VOLUMETRIC_TIER_RVA: usize = 0x8551640;
pub const VOLUMETRIC_RES_RVA: usize = 0x8551628;
pub const VOLUMETRIC_MIPS_RVA: usize = 0x855162c;

/// Verified image RVAs written by `CSettingsManager::ApplySettings` (`+0x22434a0`)
/// in `game_scarlett_master.exe` `1.0.2.1`:
/// - `LOD_SCALE_GLOBAL_RVA` (`+0xa15e200`): raw `<lodScale>` float (followed by `call +0x5edebc0`
///   which computes `clamp(lodScale, 0, 1) * 950.0 + 50.0` into `+0x6b520b0`).
/// - `SMALL_CULL_GLOBAL_RVA` (`+0x684984c`): `<smallCullThreshold>` float.
/// - `VEHICLE_LOD_BIAS_GLOBAL_RVA` (`+0x8fe0850`): `<vehicleLodBias>` float (written by `+0x5eef340`).
pub const LOD_SCALE_GLOBAL_RVA: usize = 0xa15e200;
pub const SMALL_CULL_GLOBAL_RVA: usize = 0x684984c;
pub const VEHICLE_LOD_BIAS_GLOBAL_RVA: usize = 0x8fe0850;
pub const VEHICLE_LOD_BIAS_SETTER_RVA: usize = 0x5eef340;

/// `+0x1ce8bb0`..`+0x1ce8bd3` (`game_scarlett_master.exe` `1.0.2.1`):
/// `GetShadowMapResolution(out, tier, half_flag, ...)` prologue and tier-table lookup.
pub const SHADOW_RES: Site = Site {
    at: 0x1ce8bb0,
    what: "shadow map resolution tier lookup",
    bytes: &[
        0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, // push rsi; push rdi; push rbx; sub rsp, 20h
        0xbe, 0x00, 0x04, 0x00, 0x00, // mov esi, 400h (1024 default)
        0x83, 0xfa, 0x03, // cmp edx, 3                   [+12]
        0x77, 0x0d, // ja +0xd (to +0x1ce8bce)      [+15]
        0x89, 0xd0, // mov eax, edx                 [+17]
        0x4c, 0x8d, 0x15, 0x2e, 0x64, 0x6f, 0x04, // lea r10, [+0x63deff8]        [+19]
        0x41, 0x8b, 0x34, 0x82, // mov esi, [r10+rax*4]         [+26]
        0x48, 0x8b, 0x7c, 0x24, 0x60, // mov rdi, [rsp+60h]           [+30]
    ],
};

/// `+0x1c9bea0`..`+0x1c9bece` (`game_scarlett_master.exe` `1.0.2.1`):
/// Volumetric / reflection map resolution & mip setter called from
/// `CSettingsManager::ApplySettings` (`+0x2243605 -> +0x599c810 -> +0x1c9bea0`).
pub const VOLUMETRIC_RES: Site = Site {
    at: 0x1c9bea0,
    what: "volumetric/reflection map resolution setter",
    bytes: &[
        0x31, 0xc0, // xor eax, eax
        0x85, 0xc9, // test ecx, ecx
        0xb9, 0x80, 0x00, 0x00, 0x00, // mov ecx, 80h (128)
        0xc6, 0x05, 0xc4, 0x8b, 0x8b, 0x06, 0x01, // mov byte [+0x8554a74], 1
        0x0f, 0x9f, 0xc0, // setg al                      [+16]
        0xc4, 0xe2, 0x79, 0xf7, 0xc9, // shlx ecx, ecx, eax
        0x89, 0x05, 0x82, 0x57, 0x8b, 0x06, // mov [+0x8551640], eax
        0x83, 0xc0, 0x07, // add eax, 7
        0x89, 0x0d, 0x61, 0x57, 0x8b, 0x06, // mov [+0x8551628], ecx
        0x89, 0x05, 0x5f, 0x57, 0x8b, 0x06, // mov [+0x855162c], eax
        0xc3, // ret
    ],
};

/// Replacement bytes for [`SHADOW_RES`] for `preset`.
///
/// Only bytes `12..19` (`cmp edx, 3; ja +0xd; mov eax, edx`) are changed:
/// - Table tiers replace them with `mov edx, <tier>; mov eax, edx`, keeping
///   `edx` valid for the downstream cascade/mip check (`cmp edx, 2`) at `+0x1ce8bf2`.
/// - `UltraLow1024` replaces them with `mov edx, 1; jmp +0xb` (landing on
///   `mov rdi, [rsp+60h]` at byte 30 = `+0x1ce8bce`), keeping `esi = 1024` and
///   `edx = 1`.
pub fn shadow_res_code(preset: ShadowPreset) -> Vec<u8> {
    let mut code = SHADOW_RES.bytes.to_vec();
    match preset {
        ShadowPreset::Micro512 => {
            // mov esi, 0x200 (512) at bytes 7..12; mov edx, 1; jmp +0x0b at bytes 12..19
            code[7..12].copy_from_slice(&[0xbe, 0x00, 0x02, 0x00, 0x00]);
            code[12..19].copy_from_slice(&[0xba, 0x01, 0x00, 0x00, 0x00, 0xeb, 0x0b]);
        }
        ShadowPreset::Micro768 => {
            // mov esi, 0x300 (768) at bytes 7..12; mov edx, 1; jmp +0x0b at bytes 12..19
            code[7..12].copy_from_slice(&[0xbe, 0x00, 0x03, 0x00, 0x00]);
            code[12..19].copy_from_slice(&[0xba, 0x01, 0x00, 0x00, 0x00, 0xeb, 0x0b]);
        }
        ShadowPreset::Med1536 => {
            code[12..19].copy_from_slice(&[0xba, 0x00, 0x00, 0x00, 0x00, 0x89, 0xd0]);
        }
        ShadowPreset::Low1280 => {
            code[12..19].copy_from_slice(&[0xba, 0x01, 0x00, 0x00, 0x00, 0x89, 0xd0]);
        }
        ShadowPreset::High2048 => {
            code[12..19].copy_from_slice(&[0xba, 0x02, 0x00, 0x00, 0x00, 0x89, 0xd0]);
        }
        ShadowPreset::UltraLow1024 => {
            // mov edx, 1 ; jmp +0x0b (19 + 11 = 30 -> +0x1ce8bce)
            code[12..19].copy_from_slice(&[0xba, 0x01, 0x00, 0x00, 0x00, 0xeb, 0x0b]);
        }
    }
    code
}

/// `+0x224360a`..`+0x224361a` (`game_scarlett_master.exe` `1.0.2.1`):
/// `CSettingsManager::ApplySettings` loading `<lodScale>` (`[rsi+0xd4]`),
/// writing it to `[+0xa15e200]`, and passing `xmm0` to `+0x5edebc0`
/// (`clamp(lodScale, 0, 1) * 950.0 + 50.0 -> [+0x6b520b0]`).
pub const LOD_SCALE: Site = Site {
    at: 0x224360a,
    what: "world LOD scale override",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0xd4, 0x00, 0x00, 0x00, // vmovss xmm0, [rsi+0xd4]
        0xc5, 0xfa, 0x11, 0x05, 0xe6, 0xab, 0xf1, 0x07, // vmovss [+0xa15e200], xmm0
    ],
};

/// `+0x2243651`..`+0x2243661` (`game_scarlett_master.exe` `1.0.2.1`):
/// `CSettingsManager::ApplySettings` copying `<smallCullThreshold>` (`[rsi+0x10c]`)
/// into `[+0x684984c]`.
pub const SMALL_CULL: Site = Site {
    at: 0x2243651,
    what: "small-object cull threshold override",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0x0c, 0x01, 0x00, 0x00, // vmovss xmm0, [rsi+0x10c]
        0xc5, 0xfa, 0x11, 0x05, 0xeb, 0x61, 0x60, 0x04, // vmovss [+0x684984c], xmm0
    ],
};

/// `+0x2243720`..`+0x224372d` (`game_scarlett_master.exe` `1.0.2.1`):
/// `CSettingsManager::ApplySettings` passing `<vehicleLodBias>` (`[rsi+0x184]`)
/// to `+0x5eef340` (`vmovss [+0x8fe0850], xmm0; ret`).
pub const VEHICLE_LOD_BIAS: Site = Site {
    at: 0x2243720,
    what: "vehicle LOD bias override",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x86, 0x84, 0x01, 0x00, 0x00, // vmovss xmm0, [rsi+0x184]
        0xe8, 0x13, 0xbc, 0xca, 0x03, // call +0x5eef340
    ],
};

/// Replacement bytes for [`VOLUMETRIC_RES`]: NOPs out `setg al` (`+16..+19`)
/// so `eax` remains `0`, fixing resolution to `128` and mip count to `7`.
pub fn low_volumetric_code() -> Vec<u8> {
    let mut code = VOLUMETRIC_RES.bytes.to_vec();
    code[16..19].copy_from_slice(&[0x90, 0x90, 0x90]);
    code
}

/// Replacement bytes for [`LOD_SCALE`] (`16` bytes, self-contained):
/// `mov eax, imm32; mov [+0xa15e200], eax; vmovd xmm0, eax; nop`.
/// Updates both `[+0xa15e200]` and `xmm0` for the following `call +0x5edebc0`.
pub fn lod_scale_code(scale: f32) -> Vec<u8> {
    let disp = (LOD_SCALE_GLOBAL_RVA as i64 - (LOD_SCALE.at + 5 + 6) as i64) as i32;
    let mut code = Vec::with_capacity(16);
    code.push(0xb8); // mov eax, imm32
    code.extend_from_slice(&scale.to_bits().to_le_bytes());
    code.extend_from_slice(&[0x89, 0x05]); // mov dword ptr [rip+disp], eax
    code.extend_from_slice(&disp.to_le_bytes());
    code.extend_from_slice(&[0xc5, 0xf9, 0x6e, 0xc0]); // vmovd xmm0, eax
    code.push(0x90); // nop
    code
}

/// Replacement bytes for [`SMALL_CULL`] (`16` bytes, self-contained):
/// `mov dword ptr [+0x684984c], imm32; 6x nop`.
pub fn small_cull_code(threshold: f32) -> Vec<u8> {
    let disp = (SMALL_CULL_GLOBAL_RVA as i64 - (SMALL_CULL.at + 10) as i64) as i32;
    let mut code = Vec::with_capacity(16);
    code.extend_from_slice(&[0xc7, 0x05]); // mov dword ptr [rip+disp], imm32
    code.extend_from_slice(&disp.to_le_bytes());
    code.extend_from_slice(&threshold.to_bits().to_le_bytes());
    code.extend_from_slice(&[0x90; 6]);
    code
}

/// Replacement bytes for [`VEHICLE_LOD_BIAS`] (`13` bytes, self-contained):
/// `mov dword ptr [+0x8fe0850], imm32; 3x nop`.
pub fn vehicle_lod_bias_code(bias: f32) -> Vec<u8> {
    let disp = (VEHICLE_LOD_BIAS_GLOBAL_RVA as i64 - (VEHICLE_LOD_BIAS.at + 10) as i64) as i32;
    let mut code = Vec::with_capacity(13);
    code.extend_from_slice(&[0xc7, 0x05]); // mov dword ptr [rip+disp], imm32
    code.extend_from_slice(&disp.to_le_bytes());
    code.extend_from_slice(&bias.to_bits().to_le_bytes());
    code.extend_from_slice(&[0x90; 3]);
    code
}


/// Applies requested settings before any title thread starts. Each original
/// byte sequence must match. The caller additionally verifies the original hash.
/// # Safety
/// Mapped readable image, no concurrent title execution or mapping changes.
pub unsafe fn apply_asked(base: usize, size: usize) {
    let changes = [
        (&SHADOW_RES, asked_low_shadows().map(shadow_res_code)),
        (&VOLUMETRIC_RES, asked_low_volumetric().then(low_volumetric_code)),
        (&LOD_SCALE, asked_lod_scale().map(lod_scale_code)),
        (&SMALL_CULL, asked_small_cull().map(small_cull_code)),
        (&VEHICLE_LOD_BIAS, asked_vehicle_lod_bias().map(vehicle_lod_bias_code)),
    ];
    for (site, code) in changes {
        if let Some(code) = code {
            // SAFETY: caller's promise; write verifies bounds and original bytes.
            let result = unsafe { nexus_patch::write(base, size, site, &code) };
            println!("NEXUS graphics: {}: {result:?}", site.what);
            if result != Patched::Done {
                tracing::warn!(site = site.what, ?result, "NEXUS graphics override withheld or failed");
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_sizes_match() {
        assert_eq!(shadow_res_code(ShadowPreset::UltraLow1024).len(), SHADOW_RES.bytes.len());
        assert_eq!(low_volumetric_code().len(), VOLUMETRIC_RES.bytes.len());
        assert_eq!(lod_scale_code(0.25).len(), LOD_SCALE.bytes.len());
        assert_eq!(small_cull_code(2.0).len(), SMALL_CULL.bytes.len());
        assert_eq!(vehicle_lod_bias_code(1.0).len(), VEHICLE_LOD_BIAS.bytes.len());
    }
    #[test]
    fn rejects_invalid_values() {
        assert!(parse_lod_scale("NaN").is_none());
        assert!(parse_small_cull("17").is_none());
        assert!(parse_vehicle_lod_bias("inf").is_none());
    }
}
