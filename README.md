# VODKA PRO

**An image-quality-first, NVIDIA-focused build of VODKA.**

VODKA PRO is a community build of [VODKA](https://github.com/skuza-oss/vodka), the standalone Windows x64 compatibility layer for Xbox Series titles — currently GTA VI on Xbox Series X|S. It runs the title from a copy you supply, and it is tuned for one thing: **near-reference image quality at a smooth frame rate on NVIDIA RTX hardware.**

Upstream VODKA optimises frame rate and VRAM first. VODKA PRO keeps that performance base and rebuilds the rendering path on top of it — full hardware ray tracing with ray-traced shadows, DLSS Ray Reconstruction fed straight from the game's own 6-MRT G-buffer, the stripped compute shaders restored, cloud and fog tile artefacts fixed, shadow cascades and tiled shadow shaders fixed, mip / LOD / far-field texture handling fixed, RenoDX HDR tone mapping, and 2×–4× frame generation — all shipped inside the official launcher, with a fully translated F10 settings menu and F9 performance HUD.

**This repository and its release contain no original game files, game code, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title. The project is independent of the game's developer and publisher. The layer uses replacement HLSL written by hand or adapted from the layer's own shader translation output; see `shaders/replace`.

---

## What is in this build

### DLSS Ray Reconstruction from the game's own G-buffer

The headline change is a new Ray Reconstruction path, `dlssrr`, which replaces the older Darner RR route. Instead of guessing at scene data, it unpacks the render targets the game already writes:

| Input | Source |
| --- | --- |
| Diffuse albedo / F0 | RT0 |
| Normal / roughness | RT1 |
| Specular F0 | RT2 |
| Depth, motion vectors | depth + velocity targets |

and submits proper guides to NGX: diffuse albedo, specular albedo, normal/roughness, specular hit distance, specular motion vectors, and an optional transparency responsivity mask derived from pre/post-transparency HDR colour.

The camera side reconstructs rays, near/far planes and last-frame matrices from the game's own camera constants, reprojects analytic virtual reflection points, and fades reflections out by roughness so half-rough ground stops producing motion-vector pops. When the camera is reset, stale reflection history is dropped instead of smeared across the frame.

Log lines that confirm it is live:

```text
DLSS-RR (dlssrr): 6-MRT denoiser ready state
DLSS-RR (dlssrr): 6-MRT G-buffer noted
DLSS-RR (dlssrr): first reflection dispatch captured
DLSS-RR (dlssrr): first successful evaluation
```

### Moire: screen doors, cloth and bedding

Two separate causes, found separately. They are not the same bug, and one fix does not cover the other.

**Back-facing detail (screen doors, mesh, fencing) — upstream [PR #242](https://github.com/skuza-oss/vodka/pull/242).** The signed normal-to-view dot product was being `saturate`d before it reached the environment BRDF, which collapses every back-facing normal to 0, i.e. a 90° grazing angle. This build keeps the sign at the call site and takes the absolute value inside the BRDF:

```hlsl
float ndotv = dot(n_out, -ray_dir);            // keep the sign
ndotv = max(saturate(abs(ndotv)), 0.12f);      // sanitise inside the BRDF
```

Worth knowing the limit of that fix: for a front-facing surface `dot(n, -ray) > 0`, so `abs()` is a bitwise no-op. It repairs back-facing geometry only — it cannot fix cloth that faces the camera, which is why fabric kept its moire with #242 applied.

**Cloth and bedding — two causes on our side.**

1. *The specular guide maths had diverged from upstream.* The ported `dlssrr` unpacker used a hand-rolled Lazarov/Karis fit fed **linear** roughness plus an extra `micro_occ` term, while upstream `crates/larp-gpu/src/rr/convert.rs` calls `EnvBRDFApprox2` with `alpha = roughness²`. At roughness ≈0.7 the guide came out roughly a third dark (specular albedo ≈0.036 vs ≈0.051), the denoiser demodulates colour by that guide, and a dark guide inflates the colour's specular content — so weave and normal-map detail were amplified into bright moire. The unpacker now calls upstream `EnvBRDFApprox2` verbatim: `spec = env_brdf_approx(f0, r_out * r_out, ndotv)`, matrix constants and `bias *= saturate(f0.g * 50)` included, no `micro_occ`.

2. *LOD bias stacking — the decisive one.* `LarpCity #1099` ("far-field fix") folds the console's secondary LOD bias (`LOD_BIAS_SEC`, signed 1.4 fixed point, −2.0…+1.9375) into the primary bias, and does it unconditionally: no filter gate, no anisotropy gate, no distance gate, despite the option being named after *far* textures. PC D3D12 has no secondary-bias field, so on console that value only participates in narrow sampling cases; here it becomes a constant offset on every sampler, cloth included. It stacks on `mip_bias = auto`, which at 4K + DLSS Performance is already `log2(0.5) − 1 = −2.000`, and on the title's own biases, which sit below −1 on 33 of 87 samplers. A total near −3…−4 mip levels samples far finer than the pixel footprint, and the weave pattern beats against the pixel grid.

Measured rather than assumed: with the same binary and the same shaders, switching the F10 `远景修复` (far-field fix) toggle off removed the cloth moire. The shipped Setup preset therefore writes `far_bias_fix = off` with `mip_bias = auto`.

### Full ray tracing and ray-traced shadows

- The complete LARP-RT ray tracing and RT shadow path is wired into the 0.7.0 base.
- `rr_shadow.rs` bypasses the game's spatial shadow-mask filter while Ray Reconstruction is on, so RR owns shadow denoising instead of two filters fighting over the same signal.
- Dedicated RT shadow shaders (`trace_shadow_rays.hlsli` and friends).
- Reflection resolve is split into opaque, water and alpha paths: water resolve samples by ray-grid owner, fixing 2×2 subsampling that grabbed a neighbour's pixel; alpha resolve applies sparse shift and energy normalisation so glass reflections stop gaining or losing energy.
- The 0.7.0 baseline fixes for full-resolution reflections (GI Ultra striping) are preserved.

### 57 restored stripped shaders

`crates/larp-shader/src/emit/by_hash/restored.rs` restores 57 shader programs that the shipping title strips, using `WaveWide`, `WaveWideMade`, `LanePairs`, `ConsoleBranches`, `LocalWaves` and `Replaced` strategies. Highlights:

- `AlphaTransmissionDepthTileGenerationMip1` / `Mip25` — alpha transmission depth tiles and the mip chain they feed.
- `CS_ShadowRenderTiledCascades*` / `Misc*` — blocky shadows and shadow flicker.
- `CS_GeneratePowerOfTwoMips` / `GenerateNonPowerOfTwoAlongYMips` — mip generation.
- `CS_VegetationPtFxOBBGpuSpawn` — vegetation particle spawn.
- `CS_ComputeFeedbackList`, `CS_DrawBatch` — feedback lists and stripped draw-batch branches.

### Clouds, fog and vegetation

- Fog tile bounds are recomputed rather than inherited, removing the tile seams and hard edges that show up in volumetric fog and cloud layers.
- Cloud and fog replacement shaders live in `shaders/replace`.
- `sun_leaf_alpha.hlsli` fixes vegetation alpha and sun response, so leaves are lit and shadowed instead of being evenly bright.

### Mip, LOD and far-field textures

| Item | What it does |
| --- | --- |
| `mip_bias` | F10-adjustable; `auto` derives bias from the render/display ratio; can be disabled |
| Far-field fix | Folds the console secondary LOD bias (`LOD_BIAS_SEC`) into the primary bias. **Off in the shipped preset**: on PC it has no filter, anisotropy or distance gate and stacks with `mip_bias = auto`, pushing cloth sampling 3–4 mips too sharp (see the moire section). Toggle lives in F10 |
| Mip compaction | Keeps the mip store trim/compaction path, with the full pre-compaction path available when disabled |
| AlphaTransmission mip | Mip1 / Mip25 generation restored through `restored.rs` |
| Texture sharpening | F10 `upscaler_sharpener`, RCAS by default, mip bias `auto` |
| Reflection alignment | 16-pixel alignment kept from 0.7.0, reducing horizontal streaks on reflective surfaces |

### RenoDX HDR

`crates/larp-gpu/src/renodx.rs` intercepts `CS_BakeACESWithGamutCompressTonemapOnlyLUT_QuasiLogShaper` and `PS_BlitHDRACES`, backs up the game's original 3D LUT, and bakes RenoDRT into it: Daniele's brightness curve, OkLab hue preservation, original ACES chroma. Peak brightness and paper white are adjustable live in F10 and the LUT is rebaked on change. Turning HDR or RenoDX off restores the original ACES LUT bit-for-bit. The game's blit shader, viewport and scissor state are never touched.

### Frame generation

- Native DLSS Frame Generation, 2× / 3× / 4×, with Reflex.
- `dlssg_sm86` proxies the layer's DLSS-G calls to XeSS Frame Generation, so 3× and 4× multi-frame generation also works where DLSS-G multi-frame is unavailable.
- Optional DLSS5 NR plugin (`zeXPro-dlss5nr`), 20/30/40-series per its own instructions.

### Chinese F10 menu and F9 HUD

- F10 pages: `画面`, `光线重构`, `画质详细设置`, `控制`.
- The `光线重构` page exposes the RR switch, D/E/F presets (F by default), reflection hit distance, transparency guide, reflection denoiser retention, environment BRDF, guide filtering, hit-distance hole filling and reflection motion vectors.
- F9 performance panel, pipeline-compiling banner, setting descriptions and the controls page are all translated.
- 746 CJK glyphs in `crates/larp-gpu/src/overlay/font_cn.rs`, missing-glyph count 0.

### Setup preset

`Setup.cmd` / `Setup.ps1` installs the runtime layout and writes a picture preset taken from a real in-game export rather than a fixed high/ultra template:

1. Backs up the target `settings.ini` as `settings.ini.before-setup-<time>`.
2. Replaces `[picture]` and `[untested]` wholesale.
3. Leaves every other section (keybinds, menu style, etc.) untouched.
4. No stale `resolution`, `hdr = on` or ultra keys survive from older presets.

Resolution is owned by the launcher (`launcher-config.json`), not by the preset.

### Optional GTA+ local membership probe

`apps/larp/src/gta_plus.rs` installs a memory detour for two local membership / product-status queries only, and only on a supported original executable that passes BLAKE3 verification. The executable file is never modified, and nothing is installed when verification fails or the option is off.

---

## Requirements

- **An NVIDIA GeForce RTX card (RTX 20 / 30 / 40 / 50).** This build is NVIDIA-only by design: DLSS Ray Reconstruction and DLSS Frame Generation are required for the intended image. AMD and Intel users should use [upstream VODKA](https://github.com/skuza-oss/vodka) or [LarpCity's AMD build](https://github.com/larpcity/larp/releases).
- Windows 10 or 11 x64, x86-64-v3 CPU with AVX2.
- A Direct3D 12 GPU and driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3 for direct descriptor indexing and 32-lane waves. Hardware ray tracing needs DXR.
- Direct3D 12 Agility SDK beside the executable, plus DLSS, Streamline, FidelityFX and SDL3 for the features you use.

## Quick start

1. Extract the release outside your game directory, into a writable folder.
2. Keep `vodka-launcher.exe` beside `vodka.exe` and open the launcher.
3. Point the launcher at your game folder and install the verified runtimes.
4. Run `Setup.cmd` once to lay out the runtime folders and write the picture preset.
5. Hit **Play**. Settings are written straight to `settings.ini` and the launcher config.

Command line, for the same result:

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3
$env:LARP_DLSS_PATH = Join-Path $PWD.Path 'dlss'
$env:LARP_STREAMLINE_DIR = Join-Path $PWD.Path 'streamline'
$env:LARP_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:LARP_RESOLUTION = '3840x2160'
$env:LARP_FRAME_RATE = '60'
.\vodka.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-x
```

In-game hotkeys: `F5` force on-foot · `F6` cursor lock · `F7` first person · `F8` vehicle camera auto-centre · `F9` performance HUD · `F10` settings menu · `Alt+Enter` borderless toggle.

Recommended starting point in the F10 `画面` page: DLSS Performance or Quality, Ray Reconstruction **on**, preset **F**, frame generation 4×, RCAS sharpening, mip bias `auto`, far-field fix **off**, RenoDX HDR on.

---

## Known limitations

Documented honestly rather than hidden, and inherited from the current code rather than from the release notes:

1. Reflection denoiser retention (`rr_rt_denoiser`) records and displays its level but does not yet drive the shader temporal blend. It is a status field, not an active quality control.
2. `dlssrr::unpack` still passes `previous = None`; last-frame matrices and analytic motion vectors are used instead of a full previous `ViewFrame`, so reflection history continuity can still be improved.
3. The old Darner RR code (`rr_darner.rs`, `rr_darner/`, `rr.rs`, `rr/`) is still in the source as a fallback; `dlssrr` is the default path.
4. GI Ultra still shows coloured glow banding on some foliage; High GI is the recommended setting for now.
5. Distant vegetation pop-in is reduced but not eliminated; larger grass distances and a lower small-object cull threshold help.
6. DLSS5 NR, XeSS FG and multi-frame generation are package-level components, not part of the Rust build; keep their DLLs and configs together when moving the pack.
7. Fabric moire is addressed by the two causes in the moire section above, and the shipped preset turns `far_bias_fix` off. If it ever comes back, check that far-field fix is off and that `mip_bias` is not set to a stronger negative offset than `auto`.

---

## Build from source

Requirements: Windows 10/11 x64, Rust 1.88+ (`rust-toolchain.toml` pins it), Visual Studio Build Tools with the C++ x64 workload and Windows SDK, and an x64 DirectX Shader Compiler.

```powershell
cargo build --release -p larp
```

Output: `target\release\vodka.exe`. Replacement shaders are compiled from `shaders\replace\*.hlsl` into `target\shader-replace` as part of the build, and the runtime prefers the `shader-replace` directory when present.

A runnable package needs:

```text
vodka.exe
vodka-launcher.exe
D3D12\  dlss\  dlssg_sm86\  fsr\  streamline\  mfg\
shader-replace\
mods\        (optional)
config\
Setup.cmd  Setup.ps1
```

Do not package `target\`, `*.before-setup-*`, `ReShade.log*`, `dlssg_sm86\logs\`, `dlssg_sm86\capture\` or old `vodka-before-*.exe` backups.

---

## Credits and sources

VODKA PRO is a build on other people's work. Nearly every idea here comes from an upstream project or pull request; the value added is integration, wiring, and the fixes that were missing on this path.

**Layer**

- **[VODKA](https://github.com/skuza-oss/vodka)** by **skuza** — the base this build starts from (v0.7.0, commit `ad61e45`). Performance work, launcher, shader translation, MFG-Unlocker integration and the F9/F10 overlay all originate there.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors — the original Xbox Series compatibility layer.
- **[larp / CNF build](https://github.com/roystonfernz21/CNF-larp-GTA-6)** — direct source lineage of the fork.
- **[larpcity/larp](https://github.com/larpcity/larp)** — dozens of ported CPU/GPU/DXR/shader correctness fixes used across this build.
- **[XCL](https://github.com/ivall/xcl)** by ivall — reference for title behaviour.

**Ray tracing and rendering**

- **[LARP-RT](https://github.com/larpcity/larp)** — the ray tracing, RT shadow and reflection resolve path integrated here, plus #5225 (full-resolution reflection temporal resolve under GI Ultra) and #902.
- **[Decbuan / LARP-RR](https://github.com/Decbuan)** — the 6-MRT Ray Reconstruction approach that `dlssrr` follows: reading the game's own G-buffer rather than the legacy post-process route.
- **[Darner](https://git.gtahub.st/TrustNo1/Darner)** by TrustNo1 and contributors — the original RR path in this codebase (kept as fallback), mouse/keyboard bindings, map and menu hooks, and post-processing shader strips.
- **[VODKA PR #242](https://github.com/skuza-oss/vodka/pull/242)** — the signed N·V screen-door moire fix.
- **[VODKA PR #292](https://github.com/skuza-oss/vodka/pull/292)** / **LarpCity #1937** — world LOD scale retention.
- **LarpCity #1099** — secondary LOD bias merge for far-field textures.
- **LarpCity #947** — mip store trim/compaction path.

**Colour and HDR**

- **[RenoDX](https://github.com/clshortfuse/renodx)** — RenoDRT tone mapping, Daniele's brightness curve and OkLab hue preservation. MIT-licensed colour maths; see the header of `crates/larp-gpu/src/renodx.rs`.

**Frame generation and upscaling**

- **NVIDIA DLSS, DLSS Ray Reconstruction, DLSS Frame Generation, Streamline, Reflex** — NVIDIA Corporation.
- **[Universal MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker)** by dashdogy — native DLSS-G unlocking on RTX 20/30/40.
- **Intel XeSS** — Intel Corporation, used here as the frame-generation backend behind `dlssg_sm86`.
- **AMD FidelityFX (FSR)** — Advanced Micro Devices.

**Other**

- **[VI-Ultrawide](https://github.com/outcome/VI-Ultrawide)** by outcome — ultrawide and any-resolution support.
- **[OceanDrive](https://oceanport.site/SpaYco/OceanDrive)** by SpaYco — async PSO compilation and shader-heap profile setup.
- **GIMZZY** audio and memory-leak fix pack.
- **libdeflate**, **Opus**, **SDL3**, **Archivo** (SIL OFL) and the other vendored libraries under `third-party/`, each retaining its upstream licence.

If you are the author of something used here and want the attribution worded differently, open an issue and it can be changed.

---

## Maintenance status

**Author:** GCSC666.

**This build is not maintained.** It is published as-is, because it works and because other people should be able to play with it and improve it. Expect no replies to issues, no pull request reviews and no future commits from the author. Bug reports are welcome as a record for whoever picks it up next, not as a promise of a fix.

Take the code, fork it, rip it apart, port the interesting parts upstream, ship your own build. That is the intended use. If you fix something here, sending it to VODKA or LarpCity upstream is a better outcome than keeping it in a fork.

---

## License

**GPL-3.0-or-later**, inherited from VODKA and LARP. See [LICENSE](LICENSE).

If you distribute binaries built from this source, publish the corresponding source for that exact build, including build scripts, shader sources and launcher sources, as GPLv3 section 6 requires. Third-party components keep their own licences.
