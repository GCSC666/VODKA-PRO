//! Samplers as the host describes them, from the console's sampler
//! description (`CreateSamplerX`), which names the hardware's sampler
//! fields. (Immediate samplers in shader code come decoded with the
//! translation.)

use windows::Win32::Graphics::Direct3D12::*;

/// Parses `LARP_ANISO_16`: explicit truthy (`1`, `true`, `on`, case-insensitive
/// trimmed) returns `Ok(true)`; explicit falsy (`0`, `false`, `off`) returns
/// `Ok(false)`; blank or unset returns `Ok(true)` (16x anisotropic promotion
/// on by default, so a package behaves the same on every PC); any other value
/// returns `Err(trimmed)` so the caller can warn once and fall back to default
/// (`true`).
fn parse_aniso_16(value: Option<&str>) -> Result<bool, &str> {
    let v = value.unwrap_or("").trim();
    if v.is_empty()
        || v == "1"
        || v.eq_ignore_ascii_case("true")
        || v.eq_ignore_ascii_case("on")
    {
        Ok(true)
    } else if v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("off") {
        Ok(false)
    } else {
        Err(v)
    }
}

fn resolve_aniso_16(value: Option<&std::ffi::OsStr>, on_invalid: impl FnOnce(&str)) -> bool {
    let Some(raw) = value else {
        return true;
    };
    match raw.to_str() {
        Some(s) => parse_aniso_16(Some(s)).unwrap_or_else(|bad| {
            on_invalid(bad);
            true
        }),
        None => {
            on_invalid(&raw.to_string_lossy());
            true
        }
    }
}

fn latch_aniso_16(
    cell: &std::sync::OnceLock<bool>,
    value: Option<&std::ffi::OsStr>,
    on_invalid: impl FnOnce(&str),
) -> bool {
    *cell.get_or_init(|| resolve_aniso_16(value, on_invalid))
}

/// Whether 16x anisotropic sampler promotion (`LARP_ANISO_16`, default `true`;
/// `LARP_ANISO_16=0` to opt out) is enabled for this run.
///
/// Latched once per process run via `OnceLock<bool>` so NVIDIA static sampler
/// priming (`pipeline::samplers::prime`), static root-signature promotion
/// (`pipeline::host`), and dynamic sampler translation (`sampler::console`)
/// agree by construction for the entire run regardless of NGX initialization
/// order or live F10 upscaler toggles.
pub(crate) fn aniso_16_active() -> bool {
    static ACTIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    latch_aniso_16(&ACTIVE, std::env::var_os("LARP_ANISO_16").as_deref(), |bad| {
        tracing::warn!(
            "LARP_ANISO_16=\"{bad}\" is not recognized (expected 1/true/on or 0/false/off): \
             leaving 16x anisotropic promotion off"
        );
    })
}

/// Whether a D3D12 filter code uses anisotropic filtering (standard,
/// comparison, minimum, or maximum reduction; point or linear mip).
pub(crate) fn is_anisotropic_filter(filter: u32) -> bool {
    filter & !0x181 == 0x54
}

/// Returns `s` with `max_anisotropy` promoted to a `16x` floor when
/// `promote_aniso_16` is set and `s` uses anisotropic filtering; point and
/// bilinear samplers keep their decoded value unchanged.
pub(crate) fn promote_static_sampler(
    s: &larp_shader::emit::StaticSampler,
    promote_aniso_16: bool,
) -> larp_shader::emit::StaticSampler {
    let mut out = *s;
    if promote_aniso_16 && is_anisotropic_filter(out.filter) {
        out.max_anisotropy = out.max_anisotropy.max(16).clamp(1, 16);
    }
    out
}

/// The fields both forms share.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fields {
    /// Point 0, bilinear 1, anisotropic point 2, anisotropic bilinear 3.
    mag: u32,
    min: u32,
    /// None 0, point 1, linear 2.
    mip: u32,
    /// Plain 0, minimum 1, maximum 2.
    mode: u32,
    /// Host address modes.
    address: [u32; 3],
    anisotropy: u32,
    /// Host comparison function.
    compare: u32,
    min_lod: f32,
    max_lod: f32,
    bias: f32,
    border: [f32; 4],
}

impl Fields {
    fn host(&self, promote_aniso_16: bool) -> D3D12_SAMPLER_DESC {
        let linear = |f: u32| u32::from(f == 1 || f == 3);
        let aniso = self.mag >= 2 || self.min >= 2;
        // The console compares when the instruction says so, with the
        // sampler's function; the host needs a comparison sampler for that.
        // A sampler given a real test (less ... greater-or-equal) is one;
        // never, always and none are plain samplers.
        const LESS: u32 = 2;
        const GREATER_EQUAL: u32 = 7;
        let compares = (LESS..=GREATER_EQUAL).contains(&self.compare);
        let reduction = match self.mode {
            1 => 2,
            2 => 3,
            _ => u32::from(compares),
        };
        let filter = if aniso {
            0x55
        } else {
            linear(self.min) << 4 | linear(self.mag) << 2 | u32::from(self.mip == 2)
        };
        D3D12_SAMPLER_DESC {
            Filter: D3D12_FILTER((reduction << 7 | filter) as i32),
            AddressU: D3D12_TEXTURE_ADDRESS_MODE(self.address[0] as i32),
            AddressV: D3D12_TEXTURE_ADDRESS_MODE(self.address[1] as i32),
            AddressW: D3D12_TEXTURE_ADDRESS_MODE(self.address[2] as i32),
            // Tequila 94e3ef8: leave LARP_MIP_BIAS to the shared host policy.
            MipLODBias: self.bias,
            MaxAnisotropy: if aniso {
                if promote_aniso_16 {
                    self.anisotropy.max(16).clamp(1, 16)
                } else {
                    self.anisotropy.clamp(1, 16)
                }
            } else {
                1
            },
            ComparisonFunc: D3D12_COMPARISON_FUNC(self.compare.max(1) as i32),
            BorderColor: self.border,
            MinLOD: self.min_lod,
            // Without a mip filter the console samples mip 0 only.
            MaxLOD: if self.mip == 0 {
                self.min_lod
            } else {
                self.max_lod
            },
        }
    }
}

/// Whether the console's secondary LOD bias is folded into the primary one
/// (`LARP_FAR_BIAS_FIX`, default on; the F10 picture option can turn it off
/// live). LarpCity #1099.
static FAR_BIAS_FIX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Turns the secondary-bias fold on or off for samplers made from now on.
pub fn ask_far_bias_fix(on: bool) {
    FAR_BIAS_FIX.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the secondary-bias fold is on.
pub fn far_bias_fix_on() -> bool {
    FAR_BIAS_FIX.load(std::sync::atomic::Ordering::Relaxed)
}

/// LOD_BIAS_SEC is a signed 1.4 field. Decode it before the optional
/// host-wide adjustment in mip_bias. Preserve a lone primary bias bitwise.
fn level_bias(primary: f32, secondary: f32) -> f32 {
    if !far_bias_fix_on() {
        return primary;
    }
    let finite = |v: f32| if v.is_finite() { v } else { 0.0 };
    let primary = finite(primary);
    let secondary = finite(secondary).clamp(-2.0, 31.0 / 16.0);
    let sum = if secondary == 0.0 { primary } else { primary + secondary };
    sum.clamp(D3D12_MIP_LOD_BIAS_MIN, D3D12_MIP_LOD_BIAS_MAX)
}

/// The console's sampler description (27 words): flags, magnification,
/// minification, mip and depth filters, filter mode, three address modes,
/// minimum and maximum LOD, LOD bias, secondary bias, anisotropy, its bias
/// and threshold, comparison, border color, then tuning words.
pub(crate) fn console(words: &[u32; 27]) -> D3D12_SAMPLER_DESC {
    let f = |i: usize| f32::from_bits(words[i]);
    Fields {
        mag: words[1],
        min: words[2],
        mip: words[3],
        mode: words[5],
        address: [words[6], words[7], words[8]],
        min_lod: f(9),
        max_lod: f(10),
        bias: level_bias(f(11), f(12)),
        anisotropy: words[13],
        compare: words[16],
        border: [f(17), f(18), f(19), f(20)],
    }
    .host(aniso_16_active())
}

#[cfg(test)]
mod tests {
    use super::console;

    #[test]
    fn console_combines_the_two_bias_words_before_host_policy() {
        let mut words = [0; 27];
        for (primary, secondary, expected) in [
            (0.0f32, -1.5f32, -1.5),
            (-0.25, -2.0, -2.25),
            (1.0, 3.0, 2.9375),
            (f32::NAN, -4.0, -2.0),
            (0.5, f32::INFINITY, 0.5),
            (15.0, 1.0, super::D3D12_MIP_LOD_BIAS_MAX),
            (-15.0, -2.0, super::D3D12_MIP_LOD_BIAS_MIN),
        ] {
            words[11] = primary.to_bits();
            words[12] = secondary.to_bits();
            assert_eq!(console(&words).MipLODBias, expected);
        }
    }

    #[test]
    fn console_passes_title_bias_to_the_shared_policy_unchanged() {
        let mut words = [0; 27];
        words[10] = 8.0f32.to_bits();
        for filters in [[1, 1, 2], [3, 3, 2], [0, 0, 1], [1, 1, 0]] {
            words[1..=3].copy_from_slice(&filters);
            for bias in [-1.5f32, -0.0, 0.5] {
                words[11] = bias.to_bits();
                assert_eq!(console(&words).MipLODBias.to_bits(), words[11]);
            }
        }
    }
}
