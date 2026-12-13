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

### 3.2 摩尔纹：纱门、衣服与床单

两件事，两个原因，互相不替代。

**背面细节（纱门 / 铁丝网 / 栅栏）——上游 [PR #242](https://github.com/skuza-oss/vodka/pull/242)。**
RR 的 specular guide 在传给 environment BRDF 之前，把 signed normal-to-view dot product 提前 `saturate` 了，背面法线全被压成 0（90° 掠射角）。本版改成：

```hlsl
float ndotv = dot(n_out, -ray_dir);            // 调用处保留 signed dot
ndotv = max(saturate(abs(ndotv)), 0.12f);      // BRDF 内部再取绝对值
```

注意这条修复的边界：正面朝向镜头的表面 `dot(n, -ray) > 0`，`abs()` 与改动前逐位相同，等于空操作。它只治背面几何——所以衣服、床单在打了 #242 之后照样有纹。

**衣服 / 床单——我们自己的两个原因。**

1. *specular guide 的数学跟上游不一致。* 移植的 `dlssrr` unpacker 用的是手写 Lazarov/Karis 拟合，喂**线性 roughness**，还额外加了 `micro_occ`；上游 `crates/larp-gpu/src/rr/convert.rs` 用的是 `EnvBRDFApprox2`，`alpha = roughness²`。roughness ≈0.7 时 guide 算出来大约暗三成（specular albedo ≈0.036 vs ≈0.051）。降噪器靠这个 guide 做颜色解调，guide 偏暗就会把颜色里的高光成分放大，布料织纹与 normal map 的细节于是被放大成亮纹。本版改为逐字调用上游 `EnvBRDFApprox2`：`spec = env_brdf_approx(f0, r_out * r_out, ndotv)`，矩阵常数与 `bias *= saturate(f0.g * 50)` 一并照抄，去掉 `micro_occ`。

2. *LOD bias 叠加——决定性的一条。* `LarpCity #1099`（UI 名「远景修复」）把主机的 secondary LOD bias（`LOD_BIAS_SEC`，有符号 1.4 定点，−2.0…+1.9375）无条件并进 primary bias：没有 filter 门控、没有各向异性门控、也没有距离门控，尽管这个选项名字里写着“远景”。PC 的 D3D12 根本没有第二 bias 字段，这个值在主机上只在很窄的采样场景参与，到了 PC 就变成每个 sampler 的固定偏移——近处衣服照样吃。它还叠在 `mip_bias = auto` 上：4K + DLSS Performance 下 `log2(0.5) − 1 = −2.000`；再叠上标题自己给 87 个 sampler 中 33 个写的 < −1 偏移。合计 −3…−4 级 mip，等于采样点比像素足迹细十几倍，织纹和像素网格产生拍频。

实测而非推测：同一个 exe、同一批 shader，仅把 F10「远景修复」关掉，衣服摩尔纹就消失。所以 Setup 预设里写的是 `far_bias_fix = off` + `mip_bias = auto`。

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
| 远景修复 | 把主机采样器的 secondary LOD bias 并进 primary。**出厂预设为关**：PC 上无 filter / 各向异性 / 距离门控，且与 `mip_bias = auto` 叠加会把布料采样推锐 3–4 级 mip（见 3.2）。F10 有开关 |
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
7. 布料摩尔纹的原因与修法见 3.2，出厂预设已把 `far_bias_fix` 关掉；若仍出现，先确认远景修复是关的，且 `mip_bias` 没有设成比 `auto` 更强的负偏移。

## 5. 构建

```powershell
cargo build --release -p larp
```

产物 `target/release/vodka.exe`；替换着色器构建期编译到 `target/shader-replace`。

## 6. 许可

GPL-3.0-or-later，继承自 VODKA / LARP。第三方组件保留各自许可。二进制发布需同时提供该次构建对应的完整源码。
