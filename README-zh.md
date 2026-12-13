# VODKA PRO 中文说明

> 基线：VODKA v0.7.0（`ad61e45`，[skuza-oss/vodka](https://github.com/skuza-oss/vodka)）
> 英文主说明见 [README.md](README.md)
> 本仓库不包含游戏本体、游戏资源、存档、缓存或专有 SDK 二进制。

## 1. 这是什么

不是“原版换个皮肤”，而是在 0.7.0 上继续做了四类工作：

1. 把光线重构从旧 Darner 路径换成直读游戏 6-MRT G-buffer 的 `dlssrr` 路径，并补回 PR #242 的法线/视角符号修复。
2. 把 LARP-RT 的完整光追、光追阴影、反射解析和 57 个 stripped shader 恢复接进 0.7.0。
3. 把 RenoDX HDR、F10 中文菜单、F9 中文 HUD、纹理/远景/mip 修复、DLSS/XeSS 帧生成整合进同一个包。
4. 把 Setup 改成“用当前游戏里导出的画面设置”作为预设，不再强制旧那套 high/ultra。

一句话：**0.7.0 的性能底座 + 这版的 RR/HDR/光追/着色器修复 + 中文菜单 + 可复现的 Setup 预设。**

## 2. 目录结构

```text
apps/larp/                 # vodka.exe 主程序、启动流程、GTA+ 注入
crates/larp-gpu/           # D3D12、DLSS-RR、DLSS-G、HDR、反射、纹理、着色器替换
crates/larp-game/          # 游戏内设置、Hook、GTA+ 会员查询
crates/larp-hle/           # F10 菜单、设置读写、中文字形
crates/larp-shader/        # shader 翻译、by-hash 修复、57 个 stripped shader 恢复
shaders/replace/           # 手写/修复的 HLSL 替换着色器
config/settings.ini        # Setup 使用的画面预设
Setup.cmd / Setup.ps1      # 便携安装、启动器路径、画面预设写入
Cargo.toml / Cargo.lock    # Rust 构建
```

## 3. 核心整合

### 3.1 新 DLSS-RR：`dlssrr` 6-MRT 路径

| 项目 | 内容 |
|---|---|
| 文件 | `crates/larp-gpu/src/dlssrr.rs`、`dlssrr/camera.rs`、`dlssrr/transparency.rs` |
| G-buffer | 直读 RT0（diffuse/F0）、RT1（normal/roughness）、RT2（specular F0）、深度、运动矢量 |
| 输出引导 | Diffuse Albedo、Specular Albedo、Normal/Roughness、Specular Hit Distance、Specular Motion Vector、透明层 responsivity |
| 相机 | 从游戏相机常量还原 ray、near/far、上一帧矩阵；相机重置时丢弃旧反射输入 |
| 反射 | 解析式虚拟反射点重投影；按粗糙度淡出，避免半粗糙地面运动矢量跳变 |
| 透明层 | 可选 `rr_transparency`：用透明前后 HDR 颜色算 responsivity mask |
| 阴影 | `rr_shadow.rs`：RR 开启时跳过游戏自带空间阴影 mask 滤波 |
| 日志 | `6-MRT denoiser ready state`、`6-MRT G-buffer noted`、`first reflection dispatch captured`、`first successful evaluation` |

### 3.2 PR #242：布料/衣服摩尔纹修复

RR 的 specular guide 在传给 environment BRDF 之前，把 signed normal-to-view dot product 提前 `saturate` 了，背面法线全被压成 0（90° 掠射角），于是纱门/布料类高频细节出现明亮摩尔纹。

本版改成：

```hlsl
float ndotv = dot(n_out, -ray_dir);            // 调用处保留 signed dot
ndotv = max(saturate(abs(ndotv)), 0.12f);      // BRDF 内部再取绝对值
```

文件：`crates/larp-gpu/src/dlssrr.rs`。这是上游 PR #242 的同一修复，新 `dlssrr` 路径之前漏了它。

### 3.3 LARP-RT 光追 / 光追阴影

- 保留 LARP-RT 的完整光追与光追阴影接入。
- `rr_shadow.rs` 提供 RR 下的 shadow mask 空间滤波 bypass。
- `shaders/replace/trace_shadow_rays.hlsli` 等阴影 shader。
- `reflection_color.rs`：opaque / water / alpha 三种 temporal resolve；水面按 ray-grid owner 取样，修正 2×2 子采样取邻居；玻璃 alpha sparse shift / 能量归一化。
- 保留 0.7.0 基线的全分辨率反射修复（GI Ultra 反射条纹）。

### 3.4 57 个 stripped shader 恢复

`crates/larp-shader/src/emit/by_hash/restored.rs` 恢复 57 个被 stripped 的 shader 程序，覆盖 AlphaTransmission Mip1/Mip25、阴影级联、反射、植被、雾 tile、点采样、draw batch 等，使用 `WaveWide` / `WaveWideMade` / `LanePairs` / `ConsoleBranches` / `LocalWaves` / `Replaced` 策略。

### 3.5 纹理 / mip / 远景

| 项目 | 内容 |
|---|---|
| `mip_bias` | F10 可调；`auto` 按渲染/显示比例计算；支持关闭 |
| 远景修复 | 把主机采样器的 secondary LOD bias 按有符号范围合并进 primary；F10 有开关 |
| mip compaction | 保留 mip store 的 trim/compaction 路径；关闭时走完整路径 |
| AlphaTransmission | Mip1 / Mip25 恢复 |
| 纹理锐化 | `upscaler_sharpener`，默认 RCAS |

### 3.6 RenoDX HDR

`crates/larp-gpu/src/renodx.rs` 拦截 `CS_BakeACESWithGamutCompressTonemapOnlyLUT_QuasiLogShaper` 与 `PS_BlitHDRACES`，备份原始 3D LUT，把 RenoDRT（Daniele 亮度曲线 + OkLab 色相保持 + 原版 ACES 色度）烘进 LUT；F10 实时调峰值亮度/纸白并重烘；关闭时按位恢复原始 LUT。

### 3.7 F10 / F9 中文

- F10 页面：`画面` / `光线重构` / `画质详细设置` / `控制`。
- 光线重构页：开关、预设（D/E/F，默认 F）、反射命中距离、透明层引导、反射降噪保留、环境 BRDF、引导滤波、命中距离补洞、反射运动矢量。
- 字形：`crates/larp-gpu/src/overlay/font_cn.rs`，746 个中文字形，missing 0。

## 4. 已知限制

1. `rr_rt_denoiser` 目前只记录档位并显示状态，未真正传给 shader 的 temporal blend。
2. `dlssrr::unpack` 的 `previous` 仍传 `None`，用 GPU 上一帧矩阵与解析运动矢量。
3. 旧 Darner RR 代码仍在源码中作为回退，默认走 `dlssrr`。
4. GI Ultra 彩色发光横条未解决，建议 GI 开高。
5. 植被远距离弹入/消失减轻但未根除。
6. DLSS5 NR / XeSS FG / MFG 属包级组件，不在 Rust 源码内。
7. 布料摩尔纹已在 RR guide 层修复；若仍有，属纹理级或 DLSS 级问题。

## 5. 构建

```powershell
cargo build --release -p larp
```

产物 `target/release/vodka.exe`；替换着色器构建期编译到 `target/shader-replace`。

## 6. 许可

GPL-3.0-or-later，继承自 VODKA / LARP。第三方组件保留各自许可。二进制发布需同时提供该次构建对应的完整源码。
