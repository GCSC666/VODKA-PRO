//! The title's graphics settings the layer offers the player (the
//! settings file and the menu over the game, `larp_hle::settings`):
//! where each lies in the title's settings block, its type, the values
//! offered, and when a change reaches the picture.
//!
//! The block (0x6F8 bytes) is the one `frame_settings_mgr_apply` takes
//! and makes current: a profile part at +0x10 and the system part at
//! +0x450, whose graphics part is at +0x460, its advanced graphics part
//! at +0x4E0 and its video part at +0x628. Offsets here are of the
//! block, as read in the title's code.

/// The size of a settings block.
pub const BLOCK_SIZE: usize = 0x6F8;

/// How a field is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One byte, 0 or 1.
    Bool,
    U32,
    I32,
    F32,
}

/// What an option sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A field of the title's settings block, at this offset.
    Field { at: usize, kind: Kind },
    /// The render size while an upscaler of ours answers the title's, as
    /// a part of the output size (`apps/larp` `fsr_render_size`).
    UpscalerScale,
    /// The driver's low latency mode (`larp_gpu::reflex`): 0 off, 1 on,
    /// 2 on with boost.
    Reflex,
    /// Native experimental Frame Warp & Async Reprojection (`larp_gpu::framewarp`):
    /// 0 off (default), 1 auto (NVIDIA Reflex 2 / Native), 2 nvidia, 3 native, 4 async.
    FrameWarp,
    /// What answers the title's upscaler (`larp_gpu::dlss`): 0 the
    /// title's own, 1 DLSS, 2 FSR.
    Upscaler,
    /// The upscaled picture's sharpening (`larp_gpu::sharpen`): 0 off
    /// to 1.
    Sharpening,
    /// Which sharpening filter runs on DLSS output (`larp_gpu::sharpen`):
    /// 0 AMD RCAS (default), 1 AMD CAS.
    Sharpener,
    /// DLSS Ray Reconstruction: 0 off, 1 on.
    RayReconstruction,
    /// One of the RR guide/quality options below [`RayReconstruction`].
    RayReconstructionOption(RayReconstructionOption),
    /// The pictures frame generation makes to each of the title's frames
    /// (`larp_gpu::dlssfg`): 0 none, 1 to 3.
    FrameGeneration,
    /// What generates them (`larp_gpu::dlssfg`): 1 DLSS, 2 FSR.
    FrameGenerator,
    /// The levels below the title's choice every streamed texture is asked
    /// for (`larp_gpu::cardmem` `ask_texture_drop`): 0 to 2.
    TextureDetail,
    /// The title's first-person camera: 0 off, 1 on.
    FirstPerson,
    /// Horizontal field of view in whole degrees at 16:9. Default leaves the camera alone.
    FirstPersonFov,
    /// One of the title's screen effects ([`ScreenEffect`]): 0 left out, 1 kept (the
    /// title's own look).
    ScreenEffect(ScreenEffect),
    /// A size, two u32 fields of the title's settings block: the width at
    /// `width_at`, the height at `height_at`. Its choices' values are
    /// [`size`]'s.
    OutputSize { width_at: usize, height_at: usize },
    /// How the presentation window is shown (`larp_gpu::ask_display_mode`):
    /// 0 windowed, 1 borderless fullscreen (default; Alt+Enter toggles).
    DisplayMode,
    /// HDR10 output (`larp_gpu::hdr::ask_hdr`): 0 off (SDR), 1 on (HDR10).
    Hdr,
    /// RenoDX HDR tonemapper mode (`larp_gpu::renodx`): 0 off, 1 RenoDRT.
    RenoDx,
    RenoDxPeak,
    RenoDxPaperWhite,
    /// SDR/UI paper white in nits on HDR10 output (80..=1000, default 203).
    HdrPaperWhite,
    /// Composite draw distance scale (`lod_scale`, `grass_lod`, and inverse
    /// `small_cull_threshold` for `< 100%`) applied dynamically to un-overridden fields.
    DrawScale,
    /// Live ambient & scenario pedestrian crowd density multiplier (`larp_hle::population`).
    CrowdDensity,
    /// Live road & parked vehicle traffic density multiplier (`larp_hle::population`).
    TrafficDensity,
    /// F9 performance overlay size relative to the monitor's text scale.
    PanelScale,
    /// The texture LOD bias added to the title's samplers (`larp_gpu::mip_bias`):
    /// 0 off, 1 auto (DLSS formula), 2 auto-soft (FSR/XeSS formula). An explicit
    /// number still comes by `LARP_MIP_BIAS` alone.
    MipBias,
    /// Fold the console sampler's secondary LOD bias into its primary one
    /// (`larp_gpu::sampler`): 0 off, 1 on. LarpCity #1099.
    FarBiasFix,
}

/// The RR guide and quality options, one page under Picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RayReconstructionOption {
    /// DLSS-RR preset: D (4), E (5) or F (6).
    Preset,
    /// Capture and feed the title's specular hit distance.
    HitDistance,
    /// Feed the transparency colour/mask pair when a snapshot matches.
    Transparency,
    /// Opaque reflection history cap: stock, 0.75 or 0.50.
    RtDenoiser,
    /// Environment BRDF guide.
    EnvBrdf,
    /// Guide filter.
    GuideFilter,
    /// Fill missing hit distances.
    HitFill,
    /// Feed the title's specular motion vectors.
    SpecularMotion,
}

impl Target {
    /// The text of what the layer does with one of its own options left
    /// at default; `None` for a field of the title's, whose default is the
    /// title's value.
    pub const fn layer_default(self) -> Option<&'static str> {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } => None,
            Target::Upscaler => Some("DLSS where the card has it, else FSR"),
            Target::UpscalerScale => Some("performance"),
            Target::Sharpening => Some("0.2"),
            Target::RayReconstruction => Some("off"),
            Target::RayReconstructionOption(RayReconstructionOption::Preset) => Some("F"),
            Target::RayReconstructionOption(RayReconstructionOption::HitDistance) => Some("on"),
            Target::RayReconstructionOption(RayReconstructionOption::Transparency) => Some("off"),
            Target::RayReconstructionOption(RayReconstructionOption::RtDenoiser) => Some("原始"),
            Target::RayReconstructionOption(RayReconstructionOption::EnvBrdf) => Some("on"),
            Target::RayReconstructionOption(RayReconstructionOption::GuideFilter) => Some("on"),
            Target::RayReconstructionOption(RayReconstructionOption::HitFill) => Some("on"),
            Target::RayReconstructionOption(RayReconstructionOption::SpecularMotion) => Some("on"),
            Target::Sharpener => Some("rcas"),
            Target::Reflex => Some("on"),
            Target::FrameWarp => Some("off"),
            Target::FrameGeneration => Some("off"),
            Target::FrameGenerator => Some("DLSS where the card has it, else FSR"),
            Target::TextureDetail => Some("full"),
            Target::FirstPerson => Some("off"),
            Target::FirstPersonFov => Some("game"),
            Target::ScreenEffect(_) => Some("on"),
            Target::DisplayMode => Some("borderless"),
            Target::Hdr => Some("off"),
            Target::RenoDx => Some("off"),
            Target::RenoDxPeak => Some("auto"),
            Target::RenoDxPaperWhite => Some("auto"),
            Target::HdrPaperWhite => Some("203"),
            Target::MipBias => Some("off"),
            Target::FarBiasFix => Some("on"),
            Target::DrawScale | Target::CrowdDensity | Target::TrafficDensity | Target::PanelScale => Some("100%"),
        }
    }

    /// Whether it sets fields of the title's settings block (else it is one
    /// of the layer's own options).
    pub const fn in_block(self) -> bool {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } | Target::DrawScale => true,
            Target::UpscalerScale
            | Target::Reflex
            | Target::FrameWarp
            | Target::Upscaler
            | Target::Sharpening
            | Target::Sharpener
            | Target::RayReconstruction
            | Target::RayReconstructionOption(_)
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::FirstPerson
            | Target::FirstPersonFov
            | Target::ScreenEffect(_)
            | Target::DisplayMode
            | Target::Hdr
            | Target::RenoDx
            | Target::RenoDxPeak
            | Target::RenoDxPaperWhite
            | Target::HdrPaperWhite
            | Target::MipBias
            | Target::FarBiasFix
            | Target::CrowdDensity
            | Target::TrafficDensity
            | Target::PanelScale => false,
        }
    }
}

/// One of the title's screen effects the layer can leave out ([`Target::ScreenEffect`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenEffect {
    /// Depth of field: the circle of confusion made 0 (`larp_gpu::shader_cache`).
    DepthOfField,
    /// The vignette of the final composite (`larp_gpu::shader_cache`).
    Vignette,
    /// The darker vignette when aiming or moving fast (`apps/larp` `hooks::aim_vignette`).
    AimVignette,
    /// The screen gradient behind the dark screen edges, in the composite and the
    /// local-exposure grid (`larp_gpu::shader_cache`).
    DarkEdges,
    /// Heat-haze shimmer distortion in `PS_EarlyComposite_HeatHaze_*` and
    /// `CS_*ApplyDiffusionInScattering_HeatHaze` (`larp_gpu::shader_cache`).
    HeatHaze,
}

/// A size as one number, a [`Choice`]'s value for [`Target::OutputSize`]:
/// width x 65536 + height. Both sides are below 65536, so the number is
/// below 2^32 and an f64 holds it exactly; [`size_of`] gives the two back.
pub const fn size(width: u32, height: u32) -> f64 {
    (width as u64 * 65536 + height as u64) as f64
}

/// The width and the height of a number made by [`size`].
pub fn size_of(v: f64) -> (u32, u32) {
    let n = v as u64;
    ((n >> 16) as u32, (n & 0xFFFF) as u32)
}

/// The output sizes in the title's own fixed mode list (all 16:9). Any
/// other size of the Resolution option needs `larp-ultrawide`'s
/// any-resolution patches to be shown at that size.
pub const TITLE_SIZES: [(u32, u32); 5] = [
    (3840, 2160),
    (2560, 1440),
    (1920, 1080),
    (1664, 936),
    (1280, 720),
];

/// Whether the title lists `(width, height)` itself ([`TITLE_SIZES`]).
pub fn title_lists(width: u32, height: u32) -> bool {
    TITLE_SIZES.contains(&(width, height))
}

/// The largest the title's UI plane (its second set of back buffers) gets
/// for a `width` x `height` output, for the back-buffer budget: 3840x2160
/// for the sizes it lists; for any other, the size `larp-ultrawide` lays
/// the UI out at with default HUD scale, including the pause map adjustment
/// at native scale. On Series S the patches set the plane's target to this
/// size while `larp_hle` keeps `uiResolution` at 3840x2160.
pub fn ui_plane(width: u32, height: u32) -> (u32, u32) {
    if width == 0 || height == 0 || title_lists(width, height) {
        return (3840, 2160);
    }
    let (w, h) = (f64::from(width), f64::from(height));
    let mut k = (2160.0 / h)
        .max(3840.0 / w)
        .max(1.0)
        .min(16384.0 / w.max(h));
    if (k - 1.0).abs() <= 1e-3 {
        if u64::from(width) * 9 == u64::from(height) * 16 {
            return (width, height);
        }
        k = 1.01;
    }
    ((w * k).round() as u32, (h * k).round() as u32)
}

/// The size a `LARP_RESOLUTION`-style text names, if it is one of the
/// Resolution option's choices (case ignored, e.g. `2560x1600`).
pub fn output_choice(text: &str) -> Option<(u32, u32)> {
    let def = SETTINGS
        .iter()
        .find(|s| matches!(s.target, Target::OutputSize { .. }))?;
    def.choices
        .iter()
        .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
        .map(|c| size_of(c.value))
}

/// When a changed value reaches the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// While it runs: the title does not list the field among those
    /// whose change needs a restart (`frame_settings_needs_restart_cmp`),
    /// and the change goes the way the title's own changes go (its
    /// settings manager's set, then its commit at the manager's update).
    Now,
    /// While it runs, by the title's frame reset: the title lists the
    /// field among those whose change it keeps apart
    /// (`frame_settings_needs_restart_cmp`). Its settings manager's set
    /// puts such a change into its restart-pending block and asks for a
    /// frame reset; at the next frame boundary the render thread commits
    /// the block, gives the alias pool back, runs the 48 callbacks that
    /// make the targets, pools and passes again from the current
    /// settings, and builds the pool anew (the frame reset).
    /// The change goes to the same set as one that takes
    /// effect at once.
    Reset,
    /// At the next start, for the reason given. Only [`Setting::at_launch`]
    /// options are excluded from the file and menu.
    Start(&'static str),
}

/// The page of the menu and the section of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Fields whose effect was read in the title's code, and the layer's
    /// own option.
    Picture,
    /// DLSS Ray Reconstruction guide and quality options.
    RayReconstruction,
    /// Fields the title reads whose effect on this host is not known.
    Untested,
}

/// One value offered: its text in the file and the menu, and the number
/// stored (as the field's kind; for one of the layer's own options, as its
/// [`Target`] says).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub text: &'static str,
    pub value: f64,
}

/// One option: of the file and the menu, or given at the launch alone
/// ([`Setting::at_launch`]).
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// The file's key (ours, not the title's); the option's name in the log.
    pub key: &'static str,
    pub page: Page,
    pub label: &'static str,
    /// What it does, in one line.
    pub about: &'static str,
    pub target: Target,
    pub choices: &'static [Choice],
    pub when: When,
    /// An environment variable that sets the same thing and wins over
    /// the file.
    pub env: Option<&'static str>,
}

impl Setting {
    /// Parsed and preserved in settings.ini, never listed by either settings UI.
    pub const fn ini_only(&self) -> bool {
        matches!(self.target, Target::FrameWarp)
    }


    /// Whether the option is given at the launch alone, by its environment
    /// variable: the output size, which the launcher passes through
    /// `LARP_RESOLUTION` instead of writing into `settings.ini`.
    pub const fn at_launch(&self) -> bool {
        matches!(self.target, Target::OutputSize { .. })
    }
}

/// An option given at the launch alone has a variable to be given by.
const _: () = {
    let mut i = 0;
    while i < SETTINGS.len() {
        assert!(!SETTINGS[i].at_launch() || SETTINGS[i].env.is_some());
        i += 1;
    }
};

const fn c(text: &'static str, value: f64) -> Choice {
    Choice { text, value }
}

// Keep the INI text and the slider's numeric steps identical.
macro_rules! degrees {
    ($($angle:literal),+ $(,)?) => {
        &[$(c(stringify!($angle), $angle as f64)),+]
    };
}

const SWITCH: &[Choice] = &[c("off", 0.0), c("on", 1.0)];
/// The title's quality levels (its enum table 0x146D70D18 also has
/// Custom 4 and Special 5, which are not offered).
const QUALITY: &[Choice] = &[c("low", 0.0), c("medium", 1.0), c("high", 2.0), c("ultra", 3.0)];
/// [`QUALITY`] and the table's level 4 as `ultra+`, for the ray-tracing structures alone
/// (`bvh_quality`). What 4 does there was not read here: larp-rt-ultra's guide (sov87) reads a
/// case of its own for it in the title's code (the detailed meshes at full size for rays, 16 of
/// 16 slices, wider build radii) and offers it the same way. More triangles in the structures
/// are more in the positions' pool (`larp_gpu` `rt`: `LARP_RT_POSITIONS_MB`).
const BVH_QUALITY: &[Choice] =
    &[c("low", 0.0), c("medium", 1.0), c("high", 2.0), c("ultra", 3.0), c("ultra+", 4.0)];
const DRAW_SCALE: &[Choice] = &[
    c("20%", 0.20),
    c("30%", 0.30),
    c("40%", 0.40),
    c("50%", 0.50),
    c("60%", 0.60),
    c("70%", 0.70),
    c("80%", 0.80),
    c("90%", 0.90),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
const PANEL_SCALES: &[Choice] = &[
    c("75%", 0.75),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
    c("200%", 2.0),
];

const DENSITY_SCALE: &[Choice] = &[
    c("0%", 0.0),
    c("10%", 0.10),
    c("25%", 0.25),
    c("40%", 0.40),
    c("50%", 0.50),
    c("65%", 0.65),
    c("75%", 0.75),
    c("85%", 0.85),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];

const fn field(at: usize, kind: Kind) -> Target {
    Target::Field { at, kind }
}

const fn untested(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    at: usize,
    kind: Kind,
    choices: &'static [Choice],
    when: When,
) -> Setting {
    Setting { key, page: Page::Untested, label, about, target: field(at, kind), choices, when, env: None }
}

/// Every option: those of the file and the menu in their order there, and
/// the one given at the launch alone. Left out of the
/// title's graphics, advanced graphics and video parts: what the layer's
/// presentation decides on this host (adapter and output, the other
/// resolutions, refresh rate, the window, triple buffering) and the HDR
/// fields (the layer's swap chain is not an HDR one).
pub const SETTINGS: &[Setting] = &[
    Setting {
        key: "resolution",
        page: Page::Picture,
        label: "分辨率",
        about: "游戏渲染的输出尺寸：窗口、后台缓冲和由输出派生的目标（渲染分辨率是其中一部分）。",
        // video.resolutionFullscreen: frame_settings_fill_device_cfg copies
        // it into the device config and takes the mode of that size from
        // the title's own fixed list ([`TITLE_SIZES`]; one not in it
        // becomes a listed one there, while the frame resets take the
        // setting as it is). rdev_init makes the window and the back
        // buffers at the config's size, once; nothing makes the back
        // buffers again for a changed size. For unlisted sizes (16:10
        // and 3440x1440), `apps/larp` starts `larp-ultrawide`'s any-resolution
        // patches for them, which put the size in the list and give the
        // camera, the UI and the render pools its aspect.
        target: Target::OutputSize { width_at: 0x654, height_at: 0x658 },
        choices: &[
            c("3840x2400", size(3840, 2400)),
            c("3840x2160", size(3840, 2160)),
            c("3440x1440", size(3440, 1440)),
            c("2560x1600", size(2560, 1600)),
            c("2560x1440", size(2560, 1440)),
            c("1920x1200", size(1920, 1200)),
            c("1920x1080", size(1920, 1080)),
            c("1680x1050", size(1680, 1050)),
            c("1664x936", size(1664, 936)),
            c("1280x800", size(1280, 800)),
            c("1280x720", size(1280, 720)),
        ],
        when: When::Start("游戏在启动时按此尺寸创建一次窗口和后台缓冲"),
        env: Some("LARP_RESOLUTION"),
    },
    Setting {
        key: "display_mode",
        page: Page::Picture,
        label: "窗口模式",
        about: "无边框：整屏全屏、瞬切 Alt+Tab（默认）。窗口化：带边框的可移动窗口。游戏中 Alt+Enter 切换。",
        target: Target::DisplayMode,
        choices: &[c("borderless", 1.0), c("windowed", 0.0)],
        when: When::Now,
        env: Some("LARP_DISPLAY_MODE"),
    },
    Setting {
        key: "hdr",
        page: Page::Picture,
        label: "HDR10",
        about: "HDR10 输出（BT.2020 PQ）。需要为显示器开启 Windows HDR；否则自动回退 SDR。",
        target: Target::Hdr,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("游戏启动时查询一次 HDR 能力"),
        env: Some("LARP_HDR"),
    },
    Setting {
        key: "renodx",
        page: Page::Picture,
        label: "RenoDX HDR颜色映射",
        about: "在 HDR10 显示器上使用 RenoDRT HDR 色调映射。",
        target: Target::RenoDx,
        choices: &[c("off", 0.0), c("renodx", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "renodx_peak",
        page: Page::Picture,
        label: "RenoDX 峰值亮度",
        about: "RenoDX 使用的显示器峰值亮度（nits）；auto 使用显示器报告值。",
        target: Target::RenoDxPeak,
        choices: &[
            c("auto", 0.0),
            c("400", 400.0),
            c("420", 420.0),
            c("450", 450.0),
            c("500", 500.0),
            c("550", 550.0),
            c("600", 600.0),
            c("650", 650.0),
            c("700", 700.0),
            c("750", 750.0),
            c("800", 800.0),
            c("900", 900.0),
            c("1000", 1000.0),
            c("1100", 1100.0),
            c("1200", 1200.0),
            c("1300", 1300.0),
            c("1400", 1400.0),
            c("1500", 1500.0),
            c("1600", 1600.0),
            c("1700", 1700.0),
            c("1800", 1800.0),
            c("1900", 1900.0),
            c("2000", 2000.0),
            c("4000", 4000.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "renodx_paper_white",
        page: Page::Picture,
        label: "RenoDX 纸白",
        about: "RenoDX 漫反射白参考亮度（nits）；auto 使用 HDR 纸白。",
        target: Target::RenoDxPaperWhite,
        choices: &[
            c("auto", 0.0),
            c("100", 100.0),
            c("150", 150.0),
            c("203", 203.0),
            c("250", 250.0),
            c("300", 300.0),
            c("400", 400.0),
            c("500", 500.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_paper_white",
        page: Page::Picture,
        label: "HDR 纸白",
        about: "HDR10 输出下 SDR/UI 的纸白亮度（nits，80-1000，默认 203）。",
        target: Target::HdrPaperWhite,
        choices: &[
            c("80", 80.0),
            c("100", 100.0),
            c("150", 150.0),
            c("203", 203.0),
            c("250", 250.0),
            c("300", 300.0),
            c("400", 400.0),
            c("500", 500.0),
            c("600", 600.0),
            c("700", 700.0),
            c("800", 800.0),
            c("900", 900.0),
            c("1000", 1000.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_rate",
        page: Page::Picture,
        label: "帧率上限",
        about: "游戏的目标帧率：它请求的帧间隔和游戏时钟的最小步进。",
        // video.frameRateLimit: frame_settings_apply_display_q makes the
        // target interval and the game timer's least step from it at
        // every apply.
        target: field(0x660, Kind::U32),
        choices: &[c("20", 20.0), c("30", 30.0), c("40", 40.0), c("60", 60.0)],
        when: When::Now,
        env: Some("LARP_FRAME_RATE"),
    },
    Setting {
        key: "upscaler",
        page: Page::Picture,
        label: "超分辨率",
        about: "游戏默认（TAAU）用游戏自带超分，1080p 下以 720p 渲染。选 DLSS、FSR 或 XeSS 可改变渲染比例。",
        target: Target::Upscaler,
        choices: &[c("off", 0.0), c("dlss", 1.0), c("fsr", 2.0), c("xess", 3.0)],
        when: When::Reset,
        env: Some("LARP_UPSCALER"),
    },
    Setting {
        key: "upscaler_mode",
        page: Page::Picture,
        label: "超分模式",
        about: "原生档在 DLSS 下为 DLAA。Series S 支持到 2560x1440（实验性）。1080p 下质量档以 720p 渲染。",
        target: Target::UpscalerScale,
        choices: &[
            c("native", 1.0),
            c("ultra quality", 0.77),
            c("quality", 2.0 / 3.0),
            c("balanced", 0.58),
            c("performance", 0.5),
            c("ultra performance", 1.0 / 3.0),
        ],
        when: When::Reset,
        env: Some("LARP_UPSCALER_SCALE"),
    },
    Setting {
        key: "upscaler_sharpening",
        page: Page::Picture,
        label: "超分锐化",
        about: "放大画面的锐化强度（关到 1.0）：DLSS 下运行 AMD RCAS 或 CAS，FSR 下用自带 RCAS，游戏自带超分时不锐化。",
        target: Target::Sharpening,
        choices: &[
            c("off", 0.0),
            c("0.1", 0.1),
            c("0.2", 0.2),
            c("0.3", 0.3),
            c("0.4", 0.4),
            c("0.5", 0.5),
            c("0.6", 0.6),
            c("0.7", 0.7),
            c("0.8", 0.8),
            c("0.9", 0.9),
            c("1", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SHARPENING"),
    },
    Setting {
        key: "upscaler_sharpener",
        page: Page::Picture,
        label: "DLSS 锐化器",
        about: "DLSS 使用的锐化滤镜：AMD RCAS（抗振铃+降噪，默认）或 AMD CAS（对比度自适应微对比）。即时切换。",
        target: Target::Sharpener,
        choices: &[c("rcas", 0.0), c("cas", 1.0)],
        when: When::Now,
        env: Some("LARP_SHARPENER"),
    },
    Setting {
        key: "ray_reconstruction",
        page: Page::RayReconstruction,
        label: "光线重构",
        about: "用 DLSS 为光追反射和阴影降噪。需要 nvngx_dlssd.dll。游戏的空间滤波在启动时配置。",
        target: Target::RayReconstruction,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_RR"),
    },
    Setting {
        key: "rr_preset",
        page: Page::RayReconstruction,
        label: "光线重构预设",
        about: "D 稳、E 均衡、F 最新。默认 F；画面有拖影或闪烁时换 D 试试。",
        target: Target::RayReconstructionOption(RayReconstructionOption::Preset),
        choices: &[c("D", 4.0), c("E", 5.0), c("F", 6.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_hit_distance",
        page: Page::RayReconstruction,
        label: "反射命中距离",
        about: "把游戏反射命中的距离交给光线重构。关闭后反射更容易发糊，但能排除命中数据不匹配。",
        target: Target::RayReconstructionOption(RayReconstructionOption::HitDistance),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_transparency",
        page: Page::RayReconstruction,
        label: "透明层引导",
        about: "把透明物体前后的颜色和响应遮罩交给光线重构，改善玻璃、车漆和树叶边缘。",
        target: Target::RayReconstructionOption(RayReconstructionOption::Transparency),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_rt_denoiser",
        page: Page::RayReconstruction,
        label: "反射降噪保留",
        about: "保留游戏自己的不透明反射降噪历史：“原始”最完整，0.75 / 0.50 更依赖光线重构。",
        target: Target::RayReconstructionOption(RayReconstructionOption::RtDenoiser),
        choices: &[c("原始", 1.0), c("0.75", 0.75), c("0.50", 0.50)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_env_brdf",
        page: Page::RayReconstruction,
        label: "环境 BRDF",
        about: "用环境 BRDF 作为反射材质引导。关闭可排除材质引导导致的偏色和块状反射。",
        target: Target::RayReconstructionOption(RayReconstructionOption::EnvBrdf),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_guide_filter",
        page: Page::RayReconstruction,
        label: "引导滤波",
        about: "对法线、粗糙度和高光引导做滤波，减少噪点；出现摩尔纹时可关闭。",
        target: Target::RayReconstructionOption(RayReconstructionOption::GuideFilter),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_hit_fill",
        page: Page::RayReconstruction,
        label: "命中距离补洞",
        about: "反射没有命中时用邻域补洞。水面出现黑点或针状噪点时关闭。",
        target: Target::RayReconstructionOption(RayReconstructionOption::HitFill),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "rr_specular_motion",
        page: Page::RayReconstruction,
        label: "反射运动矢量",
        about: "把游戏的高光运动矢量交给光线重构，改善车漆和玻璃的拖影；异常时关闭。",
        target: Target::RayReconstructionOption(RayReconstructionOption::SpecularMotion),
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_generation",
        page: Page::Picture,
        label: "帧生成",
        about: "在游戏帧之间生成的画面：每帧 1、2 或 3 张（2x 到 4x；FSR 为 2x；XeSS 在 NVIDIA/AMD 上 2x，Intel Arc 上最高 4x）。需要 DLSS、FSR 或 XeSS 超分。",
        target: Target::FrameGeneration,
        choices: &[c("off", 0.0), c("2x", 1.0), c("3x", 2.0), c("4x", 3.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATION"),
    },
    Setting {
        key: "frame_generator",
        page: Page::Picture,
        label: "帧生成器",
        about: "帧间画面生成方式：NVIDIA DLSS 帧生成（Streamline；RTX 40/50 或 MFG-Unlocker）、AMD FSR（任何显卡 2x）或 Intel XeSS（NVIDIA/AMD 上 2x，Intel Arc 上 2x-4x；需要 vodka.exe 旁 xess 目录中的 libxess_fg.dll + libxell.dll；重启生效）。",
        target: Target::FrameGenerator,
        choices: &[c("dlss", 1.0), c("fsr", 2.0), c("xess", 3.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATOR"),
    },
    Setting {
        key: "reflex",
        page: Page::Picture,
        label: "NVIDIA Reflex",
        about: "驱动尽可能晚地启动每帧的游戏时钟，让手柄操作更快显示。Boost 还会让显卡保持最高频率。NVIDIA 显卡。",
        target: Target::Reflex,
        choices: &[c("off", 0.0), c("on", 1.0), c("boost", 2.0)],
        when: When::Now,
        env: Some("LARP_REFLEX"),
    },
    Setting {
        key: "frame_warp",
        page: Page::Picture,
        label: "Reflex 2 Frame Warp (Experimental)",
        about: "Experimental NVIDIA Reflex 2 Frame Warp (requires nvngx_latewarp.dll in dlss/ or streamline/). Warps each HUDless 3D frame to your latest camera aim right before display while keeping the HUD unwarped. Best in 1st-person at high FPS without Frame Gen. Off by default.",
        target: Target::FrameWarp,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "texture_detail",
        page: Page::Picture,
        label: "纹理细节",
        about: "流式纹理比游戏要求的粗糙一到两级（所有距离）：每降一级大约减少显卡上最近纹理内存的四分之三。适合显存吃满的显卡（F9 面板 VRAM 行）。",
        target: Target::TextureDetail,
        choices: &[c("full", 0.0), c("1 level down", 1.0), c("2 levels down", 2.0)],
        when: When::Now,
        env: Some("LARP_TEXTURE_DETAIL"),
    },
    Setting {
        key: "mip_bias",
        page: Page::Picture,
        label: "纹理锐化（升采样补偿）",
        about: "DLSS/FSR 放大时自动给纹理加负 mip 偏移，让远景纹理保持清晰：自动 = log2(渲染宽/显示宽)-1（NVIDIA 公式），柔和 = log2(渲染宽/显示宽)（FSR/XeSS 公式）。游戏自带超分时不加。新创建的采样器立即生效。",
        target: Target::MipBias,
        choices: &[c("off", 0.0), c("auto", 1.0), c("auto-soft", 2.0)],
        when: When::Now,
        env: Some("LARP_MIP_BIAS"),
    },
    Setting {
        key: "far_bias_fix",
        page: Page::Picture,
        label: "远景修复有问题就关",
        about: "把主机采样器的次级 LOD 偏差按有符号范围合并进主偏差，改善远景纹理清晰度（LarpCity #1099）。默认开；如果远景纹理出现异常、闪烁或锐化过头，就关掉。",
        target: Target::FarBiasFix,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FAR_BIAS_FIX"),
    },
    Setting {
        key: "depth_of_field",
        page: Page::Picture,
        label: "景深",
        about: "实验性。关：无景深模糊，全部保持清晰。",
        target: Target::ScreenEffect(ScreenEffect::DepthOfField),
        choices: SWITCH,
        when: When::Start("游戏的着色器在启动时按此翻译一次"),
        env: Some("LARP_DEPTH_OF_FIELD"),
    },
    Setting {
        key: "first_person",
        page: Page::Picture,
        label: "第一人称",
        about: "步行和驾驶时切换到角色视角。F7 也可切换。仅游戏版本 1.0.2.1。",
        target: Target::FirstPerson,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FIRST_PERSON"),
    },
    Setting {
        key: "first_person_fov",
        page: Page::Picture,
        label: "First-person FOV",
        about: "Base horizontal field of view at 16:9. Zoom still works.",
        target: Target::FirstPersonFov,
        choices: degrees![
            70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
            80, 81, 82, 83, 84, 85, 86, 87, 88, 89,
            90, 91, 92, 93, 94, 95, 96, 97, 98, 99,
            100, 101, 102, 103, 104, 105, 106, 107, 108, 109,
            110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120,
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "vignette",
        page: Page::Picture,
        label: "暗角",
        about: "实验性。关：画面四角不压暗（最终通道稍慢）。",
        target: Target::ScreenEffect(ScreenEffect::Vignette),
        choices: SWITCH,
        when: When::Start("游戏的着色器在启动时按此翻译一次"),
        env: Some("LARP_VIGNETTE"),
    },
    Setting {
        key: "aim_vignette",
        page: Page::Picture,
        label: "瞄准与速度暗角",
        about: "实验性，仅游戏版本 1.0.2.1。关：瞄准或快速移动时无暗角，曝光也保持不变。",
        target: Target::ScreenEffect(ScreenEffect::AimVignette),
        choices: SWITCH,
        when: When::Start("游戏的代码在运行前按此打补丁一次"),
        env: Some("LARP_AIM_VIGNETTE"),
    },
    Setting {
        key: "dark_edges",
        page: Page::Picture,
        label: "屏幕边缘压暗",
        about: "实验性，部分。如出现方块请重新开启。关：顶部、底部和两侧不压暗。",
        target: Target::ScreenEffect(ScreenEffect::DarkEdges),
        choices: SWITCH,
        when: When::Start("游戏的着色器在启动时按此翻译一次"),
        env: Some("LARP_DARK_EDGES"),
    },
    Setting {
        key: "heat_haze",
        page: Page::Picture,
        label: "热浪扭曲",
        about: "实验性。关：跳过热浪扭曲，同时保持天空和大气完整。",
        target: Target::ScreenEffect(ScreenEffect::HeatHaze),
        choices: SWITCH,
        when: When::Start("游戏的着色器在启动时按此翻译一次"),
        env: Some("LARP_HEAT_HAZE"),
    },
    Setting {
        key: "draw_scale",
        page: Page::Picture,
        label: "绘制距离缩放",
        about: "缩放物体和草地细节距离，并将 100% 以下的小物体剔除提高，实时削减 CPU 绘制调用。",
        target: Target::DrawScale,
        choices: DRAW_SCALE,
        when: When::Now,
        env: Some("LARP_DRAW_SCALE"),
    },
    Setting {
        key: "crowd_density",
        page: Page::Picture,
        label: "人群密度",
        about: "实时缩放环境行人和场景生成密度（0% 到 150%），削减 CPU AI 和绘制负载（1.0.2.1）。",
        target: Target::CrowdDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_CROWD_DENSITY"),
    },
    Setting {
        key: "traffic_density",
        page: Page::Picture,
        label: "交通密度",
        about: "实时缩放道路和停放车辆生成密度（0% 到 150%），削减 CPU 模拟和绘制负载（1.0.2.1）。",
        target: Target::TrafficDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_TRAFFIC_DENSITY"),
    },
    Setting {
        key: "scaling_mode",
        page: Page::Picture,
        label: "渲染分辨率(游戏)",
        about: "游戏自带渲染分辨率占输出尺寸的比例；DLSS 或 FSR 放大时改用其尺寸。",
        // advancedGraphics.scalingMode: frame_render_ratio_by_mode_q.
        target: field(0x594, Kind::I32),
        choices: &[
            c("1/1", 0.0),
            c("1/2", 1.0),
            c("2/3", 2.0),
            c("3/4", 3.0),
            c("4/5", 4.0),
            c("5/6", 5.0),
            c("7/8", 6.0),
            c("9/10", 7.0),
            c("11/12", 8.0),
            c("14/15", 9.0),
            c("29/30", 10.0),
        ],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "taa",
        page: Page::Picture,
        label: "时间抗锯齿",
        about: "游戏的时间抗锯齿：0 关闭，大于 0 开启（1 为游戏默认）。",
        // graphics.taa: frame_settings_apply_sharpen_taa_fsr (> 0, == 1).
        target: field(0x4CC, Kind::I32),
        choices: &[c("0", 0.0), c("1", 1.0), c("2", 2.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur",
        page: Page::Picture,
        label: "动态模糊",
        about: "游戏的动态模糊。",
        // advancedGraphics.motionBlur: frame_settings_apply_motion_blur.
        target: field(0x56C, Kind::Bool),
        choices: SWITCH,
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur_limit",
        page: Page::Picture,
        label: "动态模糊上限",
        about: "最长模糊：动态模糊长度的上限（游戏默认为 16）。",
        // advancedGraphics.motionBlurLimit: read every frame by
        // frame_settings_apply_motion_blur.
        target: field(0x570, Kind::F32),
        choices: &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "motion_blur_scale",
        page: Page::Picture,
        label: "动态模糊强度",
        about: "动态模糊强度，长度的系数（游戏默认为 1）。",
        target: field(0x574, Kind::F32),
        choices: &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "gamma",
        page: Page::Picture,
        label: "伽马",
        about: "画面伽马，游戏默认 15 时为 2.4（伽马 x 0.0533 + 1.6）。",
        // graphics.gamma: frame_render_settings_init_q at the renderer's
        // start, and frame_settings_listener_gamma_q, a listener of the
        // settings manager's, at every apply that changes it.
        target: field(0x490, Kind::U32),
        choices: &[
            c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0),
            c("8", 8.0), c("9", 9.0), c("10", 10.0), c("11", 11.0), c("12", 12.0), c("13", 13.0), c("14", 14.0),
            c("15", 15.0), c("16", 16.0), c("17", 17.0), c("18", 18.0), c("19", 19.0), c("20", 20.0), c("21", 21.0),
            c("22", 22.0), c("23", 23.0), c("24", 24.0), c("25", 25.0), c("26", 26.0), c("27", 27.0), c("28", 28.0),
            c("29", 29.0), c("30", 30.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "sync_interval",
        page: Page::Picture,
        label: "垂直同步间隔",
        about: "显示器每帧刷新次数；仅当帧率上限为 0 时决定帧率。",
        // video.vSync: frame_settings_target_fps.
        target: field(0x664, Kind::U32),
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "panel_scale",
        page: Page::Picture,
        label: "性能面板大小",
        about: "调整 F9 性能面板及其文字大小。过大时会缩小以适配屏幕。",
        target: Target::PanelScale,
        choices: PANEL_SCALES,
        when: When::Now,
        env: Some("LARP_PANEL_SCALE"),
    },
    untested("desired_fps", "期望帧率", "游戏在帧率上限之外保持的帧率；未找到读取它的代码。", 0x49c, Kind::U32, &[c("30", 30.0), c("40", 40.0), c("60", 60.0)], When::Now),
    untested("directional_shadow_quality", "阳光阴影质量", "太阳阴影的质量。", 0x4a0, Kind::I32, QUALITY, When::Reset),
    untested("global_illumination_quality", "全局光照质量", "全局光照的质量。", 0x4a8, Kind::I32, QUALITY, When::Reset),
    untested("graphics_quality_preset", "画质预设", "游戏的画质预设编号；未找到读取它的代码。", 0x4ac, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("lighting_quality", "光照质量", "光照的质量。", 0x4b4, Kind::I32, QUALITY, When::Now),
    untested("local_shadow_quality", "局部阴影质量", "局部灯光阴影的质量。", 0x4b8, Kind::I32, QUALITY, When::Reset),
    untested("mirror_quality", "镜面质量", "镜面反射的质量。", 0x4bc, Kind::I32, QUALITY, When::Reset),
    untested("particle_quality", "粒子质量", "粒子的质量。", 0x4c0, Kind::I32, QUALITY, When::Now),
    untested("reflection_quality", "反射质量", "反射的质量。", 0x4c4, Kind::I32, QUALITY, When::Start("有报告称游戏中更改反射质量后崩溃")),
    untested("subsurface_scatter_quality", "次表面散射", "次表面散射的质量（皮肤之类）。", 0x4c8, Kind::I32, QUALITY, When::Reset),
    untested("tessellation", "曲面细分", "曲面细分级别。", 0x4d0, Kind::I32, QUALITY, When::Now),
    untested("texture_quality", "纹理质量", "纹理质量；未找到读取它的代码。", 0x4d4, Kind::I32, QUALITY, When::Now),
    untested("volumetrics_quality", "体积效果质量", "体积效果的质量（雾、光束）。", 0x4d8, Kind::I32, QUALITY, When::Now),
    untested("water_quality", "水面质量", "水面的质量。", 0x4dc, Kind::I32, QUALITY, When::Now),
    untested("async_compute_enabled", "异步计算", "允许游戏在异步计算队列上运行工作。", 0x4f0, Kind::Bool, SWITCH, When::Now),
    untested("alpha_transmission", "薄面透光", "光线穿过薄表面的质量（树叶、布料）。", 0x4f4, Kind::I32, QUALITY, When::Now),
    untested("bvh_quality", "光追结构质量", "光追结构的质量。", 0x4f8, Kind::I32, BVH_QUALITY, When::Now),
    untested("damage_models_enabled", "损伤模型", "车辆和物体的损伤模型。", 0x4fc, Kind::Bool, SWITCH, When::Now),
    untested("decal_quality", "贴花质量", "贴花的质量。", 0x500, Kind::I32, QUALITY, When::Now),
    untested("decoration_resolution_shift", "装饰纹理降级", "装饰纹理的分辨率，按 2 的幂降级。", 0x504, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Reset),
    untested("deepsurface_quality", "深层表面质量", "深层表面的质量（可形变的雪、泥、沙）。", 0x508, Kind::I32, QUALITY, When::Reset),
    untested("directional_screen_space_shadow_quality", "阳光屏幕空间阴影", "太阳屏幕空间阴影的质量。", 0x50c, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("fur_display_quality", "毛发显示质量", "毛发的质量。", 0x514, Kind::I32, QUALITY, When::Now),
    untested("grass_lod", "草地细节距离", "草地细节的距离缩放。", 0x518, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("hair_gpu_memory_budget", "头发显存预算", "显卡上头发占用的显存预算。", 0x51c, Kind::I32, QUALITY, When::Now),
    untested("hair_simulation_quality", "头发模拟质量", "头发模拟的质量。", 0x520, Kind::I32, QUALITY, When::Now),
    untested("lod_scale", "物体细节距离", "物体细节的距离缩放。", 0x524, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_global", "纹理距离：全部", "全部纹理的细节距离缩放。", 0x528, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_mat_high", "纹理距离：高质量材质", "高质量材质纹理的细节距离缩放。", 0x52c, Kind::F32, &[c("0.0625", 0.0625), c("0.125", 0.125), c("0.1875", 0.1875), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("tex_lod_scale_mat_med", "纹理距离：中质量材质", "中质量材质纹理的细节距离缩放。", 0x530, Kind::F32, &[c("0.125", 0.125), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("2", 2.0)], When::Now),
    untested("tex_lod_scale_mat_low", "纹理距离：低质量材质", "低质量材质纹理的细节距离缩放。", 0x534, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_buildings", "纹理距离：建筑", "建筑纹理的细节距离缩放。", 0x538, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_objects", "纹理距离：物体", "物体纹理的细节距离缩放。", 0x53c, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_hd", "纹理距离：高清模型", "高清模型纹理的细节距离缩放。", 0x540, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_orphan_hd", "纹理距离：独立高清", "无父级高清模型纹理的细节距离缩放。", 0x544, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_lod", "纹理距离：远景", "远景模型纹理的细节距离缩放。", 0x548, Kind::F32, &[c("0.5", 0.5), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("tex_lod_scale_slod1", "纹理距离：超远 1", "超远景模型（1 级）纹理的细节距离缩放。", 0x54c, Kind::F32, &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("16", 16.0)], When::Now),
    untested("tex_lod_scale_slod2", "纹理距离：超远 2", "超远景模型（2 级）纹理的细节距离缩放。", 0x550, Kind::F32, &[c("2", 2.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("32", 32.0)], When::Now),
    untested("tex_lod_scale_slod3", "纹理距离：超远 3", "超远景模型（3 级）纹理的细节距离缩放。", 0x554, Kind::F32, &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("64", 64.0)], When::Now),
    untested("tex_lod_scale_slod4", "纹理距离：超远 4", "超远景模型（4 级）纹理的细节距离缩放。", 0x558, Kind::F32, &[c("8", 8.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("48", 48.0), c("64", 64.0), c("128", 128.0)], When::Now),
    untested("small_cull_threshold", "小物体剔除尺寸", "小于该尺寸的小物体不绘制。", 0x55c, Kind::F32, &[c("0", 0.0), c("0.5", 0.5), c("1", 1.0), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("max_tex_upgrades_per_frame", "每帧纹理升级数", "流送器每帧最多升级的纹理细节数量。", 0x560, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("5", 5.0), c("10", 10.0), c("20", 20.0), c("40", 40.0)], When::Now),
    untested("texture_streaming_quality", "纹理流送质量", "纹理流送的质量。", 0x564, Kind::I32, QUALITY, When::Now),
    untested("lens_flares_screen_res_div_exponent", "镜头光晕分辨率降级", "镜头光晕的分辨率，按屏幕的 2 的幂除法。", 0x568, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)], When::Now),
    untested("ped_max_texture_quality", "人物纹理上限", "人物最高纹理质量。", 0x57c, Kind::I32, QUALITY, When::Now),
    untested("ped_prop_max_texture_quality", "人物道具纹理上限", "人物道具的最高纹理质量。", 0x580, Kind::I32, QUALITY, When::Now),
    untested("pom_quality", "视差遮蔽质量", "视差遮蔽贴图的质量。", 0x584, Kind::I32, QUALITY, When::Now),
    untested("rt_directional_shadows", "光追阳光阴影", "太阳的光追阴影。", 0x588, Kind::I32, QUALITY, When::Now),
    untested("rt_local_shadows", "光追局部灯光阴影", "局部灯光的光追阴影。", 0x58c, Kind::I32, QUALITY, When::Now),
    untested("rt_lod_light_shadows", "光追远景灯光", "远景灯光的光追阴影。", 0x590, Kind::Bool, SWITCH, When::Now),
    untested("rt_dynamic_shadows", "光追动态阴影", "移动物体的光追阴影。", 0x591, Kind::Bool, SWITCH, When::Now),
    untested("shadow_alpha_shadow_quality", "透光表面阴影质量", "透明表面阴影的质量。", 0x59c, Kind::I32, QUALITY, When::Now),
    untested("shadow_alpha_tinted_shadows", "透光表面着色阴影", "透明表面的着色阴影。", 0x5a0, Kind::Bool, SWITCH, When::Now),
    untested("shadow_grass_shadows", "草地阴影", "草地阴影的质量。", 0x5a4, Kind::I32, QUALITY, When::Now),
    untested("shadow_long_shadows", "长阴影", "长阴影。", 0x5a8, Kind::Bool, SWITCH, When::Now),
    untested("shadow_particle_shadows", "粒子阴影", "粒子的阴影。", 0x5a9, Kind::Bool, SWITCH, When::Now),
    untested("shadow_soft_shadows", "软阴影", "软阴影。", 0x5ac, Kind::I32, QUALITY, When::Reset),
    untested("sharpen_intensity", "锐化强度（高级）", "高级部分里的第二个锐化强度；未找到读取它的代码。", 0x5b4, Kind::F32, &[c("0", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5), c("2", 2.0)], When::Now),
    untested("ssro_sample_count", "屏幕空间采样数", "屏幕空间反射和遮蔽的采样数。", 0x5b8, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("transfer_queues_enabled", "传输队列", "允许游戏使用其传输队列。", 0x5c4, Kind::Bool, SWITCH, When::Now),
    untested("tree_quality", "树木质量", "树木的质量。", 0x5c8, Kind::I32, QUALITY, When::Now),
    untested("tree_tessellation_enabled", "树木曲面细分", "树木的曲面细分。", 0x5cc, Kind::Bool, SWITCH, When::Now),
    untested("imposter_quality", "远景替代质量", "远景替代物（远处物体的平面替身）的质量。", 0x5d0, Kind::I32, QUALITY, When::Now),
    untested("vehicle_lod_bias", "车辆细节偏移", "车辆的细节偏移。", 0x5d4, Kind::F32, &[c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("vehicle_max_texture_quality", "车辆纹理上限", "车辆最高纹理质量。", 0x5d8, Kind::I32, QUALITY, When::Now),
    untested("vehicle_hd_count", "高清车辆数", "同时保持高清的车辆数量。", 0x5dc, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0)], When::Now),
    untested("volumetrics_lighting_quality", "体积光照质量", "体积效果光照的质量。", 0x5e0, Kind::I32, QUALITY, When::Reset),
    untested("volumetrics_raymarch_resolution_unclamped", "体积效果全分辨率", "体积效果的光线步进以未限制的分辨率运行。", 0x5e8, Kind::Bool, SWITCH, When::Reset),
    untested("water_lighting_quality", "水面光照质量", "水面光照的质量。", 0x5ec, Kind::I32, QUALITY, When::Reset),
    untested("water_reflection_res_x", "水面反射宽度", "水面反射的宽度。", 0x5f0, Kind::I32, &[c("256", 256.0), c("512", 512.0), c("1024", 1024.0), c("2048", 2048.0)], When::Now),
    untested("water_reflection_res_y", "水面反射高度", "水面反射的高度。", 0x5f4, Kind::I32, &[c("128", 128.0), c("256", 256.0), c("512", 512.0), c("1024", 1024.0)], When::Now),
    untested("water_reflection_ssr", "水面屏幕空间反射", "水面上的屏幕空间反射。", 0x5f8, Kind::Bool, SWITCH, When::Now),
    untested("water_simulation_quality", "水面模拟质量", "水面模拟的质量。", 0x604, Kind::I32, QUALITY, When::Reset),
    untested("water_surface_wave_sim_quality", "水面波浪模拟", "水面波浪模拟的质量。", 0x608, Kind::I32, QUALITY, When::Now),
    untested("water_tessellation_quality", "水面曲面细分", "水面的曲面细分。", 0x60c, Kind::I32, QUALITY, When::Now),
    untested("weapon_max_texture_quality", "武器纹理上限", "武器最高纹理质量。", 0x610, Kind::I32, QUALITY, When::Now),
    untested("world_height_shadow_quality", "高度图阴影质量", "世界高度图阴影的质量。", 0x614, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("map_msaa", "地图多重采样", "地图的多重采样。", 0x618, Kind::Bool, SWITCH, When::Now),
    untested("vrs_enabled", "可变速率着色", "可变速率着色。", 0x619, Kind::Bool, SWITCH, When::Now),
    untested("timecycle_quality", "时段效果质量", "时段（昼夜）效果的质量。", 0x61c, Kind::I32, QUALITY, When::Now),
    untested("manual_mip_bias", "纹理层级偏移", "手动添加的纹理层级偏移（低于 0 更锐，高于 0 更糊）。", 0x620, Kind::F32, &[c("-2", -2.0), c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: usize) -> usize {
        let mut lines = 1;
        let mut col = 0;
        for word in text.split_whitespace() {
            let w = word.chars().count();
            if col > 0 && col + 1 + w <= width {
                col += 1 + w;
            } else {
                if col > 0 {
                    lines += 1;
                }
                col = w;
            }
        }
        lines
    }

    #[test]
    fn resolution_offers_listed_and_patched_sizes_in_descending_order() {
        let def = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        let sizes: Vec<(u32, u32)> = def.choices.iter().map(|c| size_of(c.value)).collect();
        assert!(sizes.windows(2).all(|pair| pair[0] > pair[1]));
        for (w, h) in TITLE_SIZES {
            assert!(sizes.contains(&(w, h)), "{w}x{h}");
            assert!(title_lists(w, h));
        }
        for c in def.choices {
            let (w, h) = size_of(c.value);
            assert_eq!(c.text, format!("{w}x{h}"));
            assert_eq!(output_choice(&c.text.to_uppercase()), Some((w, h)));
            // Only offer unlisted sizes covered by the hosted patches.
            if !title_lists(w, h) {
                assert!(w * 10 == h * 16 || (w, h) == (3440, 1440), "{w}x{h}");
                assert!((640..=7680).contains(&w) && (360..=4320).contains(&h));
            }
        }
        assert_eq!(ui_plane(2560, 1600), (3840, 2400));
        assert_eq!(ui_plane(1920, 1200), (3840, 2400));
        assert_eq!(ui_plane(3840, 2400), (3878, 2424));
        assert_eq!(ui_plane(5120, 2160), (5171, 2182));
        assert_eq!(ui_plane(1920, 1080), (3840, 2160));
        assert_eq!(output_choice(" 2560x1600 "), Some((2560, 1600)));
        assert!(!title_lists(2560, 1600));
        assert_eq!(output_choice("3441x1440"), None);
    }

    #[test]
    fn ultrawide_preset_requests_the_any_resolution_patches_at_launch() {
        let def = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        assert!(def.at_launch());
        assert_eq!(def.env, Some("LARP_RESOLUTION"));
        let (w, h) = output_choice(" 3440X1440 ").unwrap();
        assert_eq!((w, h), (3440, 1440));
        assert!(!title_lists(w, h));
        assert_eq!(ui_plane(w, h), (5160, 2160));
    }

    #[test]
    fn native_mode_and_series_s_help_fit_the_menu() {
        let mode = SETTINGS.iter().find(|s| s.key == "upscaler_mode").unwrap();
        assert!(lines(mode.about, 74) <= 2);
        for size in ["1920x1080", "2560x1440"] {
            assert!(mode.about.contains(size));
            assert!(output_choice(size).is_some());
        }
        assert!(mode.choices.iter().any(|c| c.text == "native" && c.value == 1.0));
        assert!(mode.choices.iter().any(|c| c.text == "quality" && c.value == 2.0 / 3.0));
    }

    #[test]
    fn panel_scale_is_a_live_picture_setting() {
        let def = SETTINGS.iter().find(|s| s.key == "panel_scale").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::PanelScale);
        assert_eq!(def.target.layer_default(), Some("100%"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert_eq!(def.when, When::Now);
        assert_eq!(def.env, Some("LARP_PANEL_SCALE"));
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
        assert_eq!(def.choices.len(), 5);
        for (choice, percent) in def.choices.iter().zip([75, 100, 125, 150, 200]) {
            assert_eq!(choice.text, format!("{percent}%"));
            assert_eq!(choice.value, f64::from(percent) / 100.0);
        }
    }

    #[test]
    fn every_key_is_in_the_table_once() {
        for (n, s) in SETTINGS.iter().enumerate() {
            assert!(SETTINGS[n + 1..].iter().all(|o| o.key != s.key), "{}", s.key);
            if let Some(env) = s.env {
                assert!(SETTINGS[n + 1..].iter().all(|o| o.env != Some(env)), "{env}");
            }
        }
    }

    #[test]
    fn the_screen_effects_keep_the_titles_look_unless_asked() {
        let keys = ["depth_of_field", "vignette", "aim_vignette", "dark_edges", "heat_haze"];
        for key in keys {
            let s = SETTINGS.iter().find(|s| s.key == key).expect(key);
            assert!(matches!(s.target, Target::ScreenEffect(_)), "{key}");
            assert_eq!(s.page, Page::Picture, "{key}");
            assert_eq!(s.choices, SWITCH, "{key}");
            assert_eq!(s.target.layer_default(), Some("on"), "{key}");
            assert!(!s.target.in_block(), "{key}");
            assert!(!s.at_launch(), "{key}");
            assert!(matches!(s.when, When::Start(_)), "{key}");
            assert_eq!(s.env, Some(format!("LARP_{}", key.to_ascii_uppercase()).as_str()), "{key}");
            assert!(s.about.starts_with("实验性"), "{key}");
            assert!(lines(s.about, 74) <= 2, "{key}: {}", s.about);
        }
    }
}
