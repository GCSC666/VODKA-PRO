//! 设置菜单与性能面板的中文文案：英文原文 → 中文。
//!
//! 菜单只认识 `larp_game::settings` 里的英文串；这里把每个串对到中文，
//! 绘制时经 [`tf`] 取，取不到就原样显示（数字、单位之类不必进表）。

/// 一张英文 → 中文的表。键与 `larp_game::settings` 的 `label`、`about`、
/// 选项文本、以及覆盖层自己的提示一一对应。
static TABLE: &[(&str, &str)] = &[
    // —— 画面页 ——
    ("Resolution", "分辨率"),
    (
        "Output size the title renders at: its window, its back buffers and the targets sized from the output (the render size is a part of it).",
        "游戏渲染的输出尺寸：窗口、后台缓冲和按输出尺寸分配的渲染目标（渲染尺寸是它的一部分）。",
    ),
    ("Window mode", "窗口模式"),
    (
        "Borderless: fills the whole monitor with Direct Flip and instant Alt+Tab (default). Windowed: standard movable window with a frame. Alt+Enter toggles while playing.",
        "无边框：占满整个显示器，支持直翻转和秒切 Alt+Tab（默认）。窗口：带边框的可拖动窗口。游戏中按 Alt+Enter 切换。",
    ),
    ("HDR10", "HDR10"),
    (
        "HDR10 output (BT.2020 PQ). Requires Windows HDR turned on for your display; falls back cleanly to SDR otherwise.",
        "HDR10 输出（BT.2020 PQ）。需要在 Windows 里为显示器开启 HDR，否则自动回落到 SDR。",
    ),
    ("Frame-rate cap", "帧率上限"),
    (
        "Frames a second the title aims for: the frame interval it asks for and the least step of its game clock.",
        "游戏目标帧率：它请求的帧间隔和游戏时钟的最小步长。",
    ),
    ("Upscaler", "超分方式"),
    (
        "What upscales the picture: NVIDIA DLSS, or AMD FSR (FSR 4 on the AMD cards that have it, else FSR 3.1), in place of the title's own, which renders at two thirds of the output size (off).",
        "用什么放大画面：英伟达 DLSS，或 AMD FSR（A 卡支持时用 FSR 4，否则 FSR 3.1），替代游戏自带的按输出三分之二渲染（关闭）。",
    ),
    ("Upscaler mode", "超分模式"),
    (
        "Render size while DLSS or FSR upscales, each side as a part of the output's: native 1.0 (DLAA under DLSS, Native AA under FSR; Series X only, needs the most VRAM), ultra quality 0.77, quality 0.667, balanced 0.58, performance 0.5, ultra performance 0.333, to the nearest multiple of 16 pixels.",
        "超分时的渲染尺寸，每边占输出的比例：原生 1.0、极高 0.77、质量 0.667、均衡 0.58、性能 0.5、极致性能 0.333，按 16 像素取整。",
    ),
    ("Upscaler sharpening", "超分锐化"),
    (
        "Sharpening strength for the upscaled picture (off to 1.0): runs AMD RCAS or CAS under DLSS, FSR's own RCAS under FSR, none with the title's own upscaler.",
        "超分后画面的锐化强度（关闭到 1.0）：DLSS 下走 AMD RCAS 或 CAS，FSR 下走自带 RCAS，游戏自带超分时不锐化。",
    ),
    ("DLSS sharpener", "DLSS 锐化器"),
    (
        "Sharpening filter used with DLSS: AMD RCAS (anti-ringing + denoise, default) or AMD CAS (contrast-adaptive micro-contrast). Switches live.",
        "DLSS 搭配的锐化滤镜：AMD RCAS（抗振铃并去噪，默认）或 AMD CAS（对比度自适应微观对比）。即时切换。",
    ),
    ("Ray Reconstruction", "光线重建"),
    (
        "Use DLSS to denoise ray-traced reflections and shadows. Requires nvngx_dlssd.dll. The title's spatial filters are configured at startup.",
        "用 DLSS 对光追反射和阴影去噪。需要 nvngx_dlssd.dll。注意：开启后水面会失去反射，水面优先时请关闭。",
    ),
    ("Frame generation", "帧生成"),
    (
        "Pictures generated between the title's frames: one, two or three to each (2x to 4x; FSR is 2x; XeSS is 2x on NVIDIA/AMD and up to 4x on Intel Arc). Needs DLSS, FSR or XeSS upscaling.",
        "在游戏帧之间插入画面：每帧 1 到 3 张（2 倍到 4 倍；FSR 只支持 2 倍；XeSS 在 N/A 卡 2 倍、Intel Arc 最高 4 倍）。需要先开超分。",
    ),
    ("Frame generator", "帧生成器"),
    (
        "What generates the pictures between the title's frames: NVIDIA DLSS frame generation (Streamline; RTX 40/50 or MFG-Unlocker), AMD FSR (2x on any card), or Intel XeSS (2x on NVIDIA/AMD, 2x-4x on Intel Arc; libxess_fg.dll + libxell.dll in xess\\ beside vodka.exe; takes effect on restart).",
        "由谁生成插帧：英伟达 DLSS（Streamline；RTX40/50 或 MFG-Unlocker）、AMD FSR（任何卡 2 倍）、Intel XeSS（N/A 卡 2 倍，Arc 2 到 4 倍）。切换后需重启。",
    ),
    ("NVIDIA Reflex", "英伟达 Reflex"),
    (
        "The driver starts each frame's game tick as late as the card can take the frame, so what the pad does shows sooner. Boost also holds the card at its highest clock. NVIDIA cards.",
        "驱动尽可能晚地开始每帧的游戏逻辑，让手柄操作更快显现。增强档还会让显卡保持最高频率。仅英伟达显卡。",
    ),
    ("Texture detail", "纹理细节"),
    (
        "Streamed textures one or two levels coarser than the title asks for, at every distance: each level down takes about three quarters off the nearest textures' memory on the card. For a card whose memory fills (the VRAM row of the panel, F9).",
        "所有距离上的流式纹理降一到两级：每降一级，离你最近的纹理显存约减少四分之三。显存吃紧时用（F9 面板的显存行）。",
    ),
    ("Depth of field", "景深"),
    (
        "Experimental. Off: no depth-of-field blur, everything stays in focus.",
        "实验性。关闭：没有景深模糊，画面全部清晰。",
    ),
    ("First-person view", "第一人称视角"),
    (
        "Switches to the character's view on foot and while driving. F7 also toggles it. Game build 1.0.2.1 only.",
        "步行和开车时切到角色视角。也可按 F7 切换。仅 1.0.2.1 版本。",
    ),
    ("Vignette", "暗角"),
    (
        "Experimental. Off: the corners of the picture are not darkened (the final pass runs a little slower).",
        "实验性。关闭：画面四角不再压暗（最后一道处理会略慢）。",
    ),
    ("Aim and speed vignette", "瞄准与疾跑暗角"),
    (
        "Experimental, game build 1.0.2.1 only. Off: no dark vignette when aiming or moving fast; the exposure then stays as it is too.",
        "实验性，仅 1.0.2.1。关闭：瞄准或高速移动时不再压暗四角，曝光也随之固定。",
    ),
    ("Dark screen edges", "屏幕暗边"),
    (
        "Experimental, partial: if square blocks show, turn it back on. Off: the top, bottom and sides are not darkened.",
        "实验性，部分生效：若出现方块就改回开启。关闭：上下左右不再压暗。",
    ),
    ("Heat haze", "热浪扭曲"),
    (
        "Experimental. Off: skips heat shimmer distortion while keeping sky and atmosphere intact.",
        "实验性。关闭：跳过热浪扭曲，天空和大气保持原样。",
    ),
    ("Draw distance scale", "绘制距离缩放"),
    (
        "Scales object and grass detail distances and raises small-object culling below 100% to cut CPU draw calls live.",
        "缩放物件和草的细节距离，低于 100% 时抬高小物件剔除，实时减少 CPU 绘制调用。",
    ),
    ("Crowd density", "人群密度"),
    (
        "Scales ambient pedestrian and scenario spawn density live (0% to 150%) to cut CPU AI and draw load (1.0.2.1).",
        "实时缩放路人与环境行人的生成密度（0% 到 150%），减轻 CPU 的 AI 与绘制负担（1.0.2.1）。",
    ),
    ("Traffic density", "车流密度"),
    (
        "Scales road and parked vehicle spawn density live (0% to 150%) to cut CPU simulation and draw load (1.0.2.1).",
        "实时缩放路上与停放车辆的生成密度（0% 到 150%），减轻 CPU 模拟与绘制负担（1.0.2.1）。",
    ),
    ("Render scale (title's)", "渲染比例（游戏）"),
    (
        "The title's own render size as a part of the output size; while DLSS or FSR upscales its size is used instead.",
        "游戏自带的渲染尺寸占输出的比例；一旦用 DLSS 或 FSR 超分，改用那边的尺寸。",
    ),
    ("Temporal anti-aliasing", "时域抗锯齿"),
    (
        "The title's temporal anti-aliasing: 0 turns it off, above 0 on (1 is the title's default).",
        "游戏自带的时域抗锯齿：0 关闭，大于 0 开启（1 是默认）。",
    ),
    ("Motion blur", "动态模糊"),
    ("The title's motion blur.", "游戏自带的动态模糊。"),
    ("Motion blur limit", "动态模糊长度"),
    (
        "Longest blur, the limit of the motion blur's length (the title's default is 16).",
        "最长模糊长度，即模糊长度的上限（游戏默认 16）。",
    ),
    ("Motion blur scale", "动态模糊强度"),
    (
        "Strength of the motion blur, a factor on its length (the title's default is 1).",
        "动态模糊的强度，取模糊长度上的倍率（游戏默认 1）。",
    ),
    ("Gamma", "伽马"),
    (
        "The picture's gamma, 2.4 at the title's default of 15 (gamma x 0.0533 + 1.6).",
        "画面伽马，游戏默认 15 时为 2.4（伽马 × 0.0533 + 1.6）。",
    ),
    ("Sync interval", "垂直同步间隔"),
    (
        "Display refreshes a frame; it sets the frame rate only while the frame-rate cap is 0.",
        "显示器刷新几次显示一帧；只在帧率上限为 0 时决定帧率。",
    ),
    // —— 画质详细设置页 ——
    ("Desired frame rate", "期望帧率"),
    (
        "A frame rate the title keeps beside the cap; no reader of it was found.",
        "游戏在帧率上限之外维持的帧率；没找到读取处。",
    ),
    ("Sun shadow quality", "太阳阴影质量"),
    ("Quality of the sun's shadows.", "太阳投下的阴影画质。"),
    ("Global illumination quality", "全局光照质量"),
    (
        "Quality of the global illumination.",
        "全局光照的画质。注意：选极高会让水面失去全部反射，本版本最高只到高。",
    ),
    ("Graphics quality preset", "画质预设"),
    (
        "The title's graphics preset number; no reader of it was found.",
        "游戏的画质预设编号；没找到读取处。",
    ),
    ("Lighting quality", "光照质量"),
    ("Quality of the lighting.", "光照的画质。"),
    ("Local shadow quality", "局部阴影质量"),
    ("Quality of the shadows of local lights.", "局部光源投下的阴影画质。"),
    ("Mirror quality", "镜面反射质量"),
    ("Quality of mirror reflections.", "镜面反射的画质。"),
    ("Particle quality", "粒子质量"),
    ("Quality of particles.", "粒子的画质。"),
    ("Reflection quality", "反射质量"),
    ("Quality of reflections.", "反射的画质。"),
    ("Subsurface scattering", "次表面散射"),
    (
        "Quality of subsurface scattering (skin and the like).",
        "皮肤等次表面散射的画质。",
    ),
    ("Tessellation", "细分曲面"),
    ("Tessellation level.", "曲面细分的等级。"),
    ("Texture quality", "纹理质量"),
    ("Texture quality; no reader of it was found.", "纹理画质；没找到读取处。"),
    ("Volumetrics quality", "体积效果质量"),
    (
        "Quality of volumetric effects (fog, light shafts).",
        "雾、光束等体积效果的画质。",
    ),
    ("Water quality", "水面质量"),
    ("Quality of water.", "水面的画质。"),
    ("Asynchronous compute", "异步计算"),
    (
        "Lets the title run work on its asynchronous compute queue.",
        "允许游戏把工作放到异步计算队列。",
    ),
    ("Light through thin surfaces", "薄面透光"),
    (
        "Quality of light through thin surfaces (leaves, cloth).",
        "树叶、布料等薄面透光的画质。",
    ),
    ("Ray-tracing structure quality", "光追结构质量"),
    ("Quality of the ray-tracing structures.", "光追加速结构的画质。"),
    ("Damage models", "损伤模型"),
    ("Damage models of vehicles and objects.", "车辆和物体的损伤变形。"),
    ("Decal quality", "贴花质量"),
    ("Quality of decals.", "贴花的画质。"),
    ("Decoration texture shift", "装饰纹理降级"),
    (
        "Resolution of decoration textures, as a power-of-two shift down.",
        "装饰纹理的分辨率，按 2 的幂向下降低。",
    ),
    ("Deep surface quality", "深层表面质量"),
    (
        "Quality of deep surfaces (snow, mud, sand that deforms).",
        "雪地、泥地、可变形沙地等深层表面的画质。",
    ),
    ("Sun screen-space shadows", "太阳屏幕空间阴影"),
    (
        "Quality of the sun's screen-space shadows.",
        "太阳的屏幕空间阴影画质。",
    ),
    ("Fur display quality", "毛发显示质量"),
    ("Quality of fur.", "毛发的画质。"),
    ("Grass detail distance", "草地细节距离"),
    ("Distance scale of grass detail.", "草地细节的距离缩放。"),
    ("Hair memory budget", "头发显存预算"),
    ("Memory budget of hair on the card.", "头发在显卡上的显存预算。"),
    ("Hair simulation quality", "头发模拟质量"),
    ("Quality of the hair simulation.", "头发模拟的画质。"),
    ("Object detail distance", "物件细节距离"),
    ("Distance scale of object detail.", "物件细节的距离缩放。"),
    ("Texture distance, all", "纹理距离·全部"),
    (
        "Texture detail distance scale, all textures.",
        "全部纹理的细节距离缩放。",
    ),
    ("Texture distance, high mat.", "纹理距离·高材质"),
    (
        "Texture detail distance scale, high-detail materials.",
        "高细节材质的纹理距离缩放。",
    ),
    ("Texture distance, medium mat.", "纹理距离·中材质"),
    (
        "Texture detail distance scale, medium-detail materials.",
        "中细节材质的纹理距离缩放。",
    ),
    ("Texture distance, low mat.", "纹理距离·低材质"),
    (
        "Texture detail distance scale, low-detail materials.",
        "低细节材质的纹理距离缩放。",
    ),
    ("Texture distance, buildings", "纹理距离·建筑"),
    ("Texture detail distance scale, buildings.", "建筑的纹理距离缩放。"),
    ("Texture distance, objects", "纹理距离·物件"),
    ("Texture detail distance scale, objects.", "物件的纹理距离缩放。"),
    ("Texture distance, HD models", "纹理距离·高清模型"),
    (
        "Texture detail distance scale, high-detail models.",
        "高细节模型的纹理距离缩放。",
    ),
    ("Texture distance, lone HD", "纹理距离·独立高清"),
    (
        "Texture detail distance scale, high-detail models without a parent.",
        "无父级高细节模型的纹理距离缩放。",
    ),
    ("Texture distance, distant", "纹理距离·远景"),
    ("Texture detail distance scale, distant models.", "远景模型的纹理距离缩放。"),
    ("Texture distance, far 1", "纹理距离·远 1"),
    (
        "Texture detail distance scale, far models, level 1.",
        "一级远景模型的纹理距离缩放。",
    ),
    ("Texture distance, far 2", "纹理距离·远 2"),
    (
        "Texture detail distance scale, far models, level 2.",
        "二级远景模型的纹理距离缩放。",
    ),
    ("Texture distance, far 3", "纹理距离·远 3"),
    (
        "Texture detail distance scale, far models, level 3.",
        "三级远景模型的纹理距离缩放。",
    ),
    ("Texture distance, far 4", "纹理距离·远 4"),
    (
        "Texture detail distance scale, far models, level 4.",
        "四级远景模型的纹理距离缩放。",
    ),
    ("Small object cull size", "小物件剔除尺寸"),
    (
        "Size under which small objects are not drawn.",
        "小于该尺寸的小物件不绘制。",
    ),
    ("Texture upgrades a frame", "每帧纹理升级数"),
    (
        "Texture detail upgrades the streamer makes a frame at most.",
        "流式系统每帧最多升级多少级纹理。",
    ),
    ("Texture streaming quality", "纹理流送质量"),
    ("Quality of texture streaming.", "纹理流送的画质。"),
    ("Lens flare resolution shift", "镜头光晕分辨率降级"),
    (
        "Resolution of lens flares, as a power-of-two division of the screen.",
        "镜头光晕的分辨率，按 2 的幂相对屏幕降低。",
    ),
    ("People texture limit", "人物纹理上限"),
    ("Highest texture quality of people.", "人物的最高纹理质量。"),
    ("People props texture limit", "人物道具纹理上限"),
    (
        "Highest texture quality of people's props.",
        "人物随身道具的最高纹理质量。",
    ),
    ("Parallax occlusion quality", "视差遮蔽质量"),
    ("Quality of parallax occlusion mapping.", "视差遮蔽贴图的画质。"),
    ("Ray-traced sun shadows", "光追太阳阴影"),
    ("Ray-traced shadows of the sun.", "太阳的光追阴影。"),
    ("Ray-traced local shadows", "光追局部阴影"),
    ("Ray-traced shadows of local lights.", "局部光源的光追阴影。"),
    ("Ray-traced distant lights", "光追远处灯光"),
    ("Ray-traced shadows of distant lights.", "远处灯光的光追阴影。"),
    ("Ray-traced moving shadows", "光追动态阴影"),
    ("Ray-traced shadows of moving objects.", "移动物体的光追阴影。"),
    ("See-through shadow quality", "透光阴影质量"),
    (
        "Quality of shadows of see-through surfaces.",
        "半透明表面投下阴影的画质。",
    ),
    ("Tinted see-through shadows", "透光染色阴影"),
    ("Tinted shadows of see-through surfaces.", "半透明表面投下的带颜色阴影。"),
    ("Grass shadows", "草地阴影"),
    ("Quality of grass shadows.", "草的阴影画质。"),
    ("Long shadows", "长阴影"),
    ("Long shadows.", "拉长的阴影。"),
    ("Particle shadows", "粒子阴影"),
    ("Shadows of particles.", "粒子投下的阴影。"),
    ("Soft shadows", "软阴影"),
    ("Soft shadows.", "边缘柔和的阴影。"),
    ("Sharpening strength (adv.)", "锐化强度（进阶）"),
    (
        "A second sharpening strength, of the advanced part; no reader of it was found.",
        "进阶部分另设的锐化强度；没找到读取处。",
    ),
    ("Screen-space samples", "屏幕空间采样数"),
    (
        "Samples of the screen-space reflection and occlusion.",
        "屏幕空间反射与遮蔽的采样数。",
    ),
    ("Transfer queues", "传输队列"),
    ("Lets the title use its transfer queues.", "允许游戏使用传输队列。"),
    ("Tree quality", "树木质量"),
    ("Quality of trees.", "树木的画质。"),
    ("Tree tessellation", "树木细分"),
    ("Tessellation of trees.", "树木的细分。"),
    ("Imposter quality", "替代体质量"),
    (
        "Quality of imposters (flat stand-ins for distant objects).",
        "远处物件的平面替代体画质。",
    ),
    ("Vehicle detail bias", "车辆细节偏移"),
    ("Detail bias of vehicles.", "车辆的细节偏移。"),
    ("Vehicle texture limit", "车辆纹理上限"),
    ("Highest texture quality of vehicles.", "车辆的最高纹理质量。"),
    ("High-detail vehicles", "高清车辆数"),
    ("Vehicles in high detail at once.", "同时保持高清的车辆数。"),
    ("Volumetric lighting quality", "体积光质量"),
    (
        "Quality of the lighting of volumetric effects.",
        "体积效果的光照画质。",
    ),
    ("Volumetric full resolution", "体积全分辨率"),
    (
        "Ray marching of volumetric effects at an unclamped resolution.",
        "体积效果按不设上限的分辨率步进。",
    ),
    ("Water lighting quality", "水面光照质量"),
    ("Quality of the lighting of water.", "水面光照的画质。"),
    ("Water reflection width", "水面反射宽度"),
    ("Width of the water reflection.", "水面反射图的宽度。"),
    ("Water reflection height", "水面反射高度"),
    ("Height of the water reflection.", "水面反射图的高度。"),
    ("Water screen-space reflection", "水面屏幕空间反射"),
    ("Screen-space reflections on water.", "水面上的屏幕空间反射。"),
    ("Water simulation quality", "水面模拟质量"),
    ("Quality of the water simulation.", "水面模拟的画质。"),
    ("Water wave simulation", "水波模拟"),
    (
        "Quality of the water surface wave simulation.",
        "水面波浪模拟的画质。",
    ),
    ("Water tessellation", "水面细分"),
    ("Tessellation of water.", "水面的细分等级。"),
    ("Weapon texture limit", "武器纹理上限"),
    ("Highest texture quality of weapons.", "武器的最高纹理质量。"),
    ("Height-map shadow quality", "地形高度阴影质量"),
    (
        "Quality of the world height-map shadows.",
        "世界高度图阴影的画质。",
    ),
    ("Map multisampling", "地图多重采样"),
    ("Multisampling of the map.", "地图的多重采样。"),
    ("Variable-rate shading", "可变着色率"),
    ("Variable-rate shading.", "可变着色率。"),
    ("Time-of-day quality", "日夜变化质量"),
    ("Quality of the time-of-day effects.", "日夜变化效果的画质。"),
    ("Texture level bias", "纹理层级偏移"),
    (
        "Texture level bias added by hand (below 0 sharper, above 0 blurrier).",
        "手动加的纹理层级偏移（小于 0 更锐，大于 0 更糊）。",
    ),
    // —— 选项值 ——
    ("off", "关"),
    ("on", "开"),
    ("low", "低"),
    ("medium", "中"),
    ("high", "高"),
    ("ultra", "极高"),
    ("ultra+", "极高+"),
    ("ultra quality", "极高画质"),
    ("balanced", "均衡"),
    ("performance", "性能"),
    ("native", "原生"),
    ("quality", "质量"),
    ("ultra performance", "极致性能"),
    ("borderless", "无边框"),
    ("windowed", "窗口"),
    ("full", "完整"),
    ("dlss", "DLSS"),
    ("fsr", "FSR"),
    ("xess", "XeSS"),
    ("rcas", "RCAS"),
    ("cas", "CAS"),
    ("boost", "增强"),
    ("2x", "2 倍"),
    ("3x", "3 倍"),
    ("4x", "4 倍"),
    ("1 level down", "降 1 级"),
    ("2 levels down", "降 2 级"),
    // —— 菜单自己的话 ——
    ("title", "游戏自带"),
];

/// `s` 的中文，取不到就原样返回。
pub fn tf(s: &str) -> &str {
    TABLE.iter().find(|(en, _)| *en == s).map_or(s, |(_, zh)| *zh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 设置里的每个 label 与 about 都有中文，值也有：菜单上不该再剩英文。
    #[test]
    fn every_setting_reads_in_chinese() {
        let mut missing = Vec::new();
        for def in larp_game::settings::SETTINGS {
            if tf(def.label) == def.label && def.label.chars().any(|c| c.is_ascii_lowercase()) {
                missing.push(def.label);
            }
            if tf(def.about) == def.about {
                missing.push(def.about);
            }
            for choice in def.choices {
                let text = choice.text;
                // 分辨率、型号之类带数字的写法没有可翻的词。
                let is_value = text.chars().all(|c| c.is_ascii_digit() || c == 'x' || c == '.' || c == '-' || c == '%' || c == '/');
                if tf(text) == text && !is_value && text != "HDR10" {
                    missing.push(text);
                }
            }
        }
        missing.sort_unstable();
        missing.dedup();
        assert!(missing.is_empty(), "还没翻的串：{missing:?}");
    }
}