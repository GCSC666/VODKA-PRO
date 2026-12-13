//! Optional DLSS-RR input recorded before the forward transparency pass.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R16G16B16A16_FLOAT;
use windows::core::Interface;

use super::{CaptureKind, GBUF_RING, GuideSnapshot, TRANSPARENCY_POOL, capture_texture, ready, wanted};
use crate::{host::HostList, object::This};

static REQUESTED: AtomicBool = AtomicBool::new(true);
static UNAVAILABLE: AtomicBool = AtomicBool::new(false);
static SNAPSHOTS: Mutex<Vec<FrameSnapshot>> = Mutex::new(Vec::new());

struct FrameSnapshot {
    color: usize,
    depth: usize,
    frame: u64,
    snapshot: Option<GuideSnapshot>,
}

pub(super) fn ask(on: bool) {
    REQUESTED.store(on, Relaxed);
}

pub(crate) fn requested() -> bool {
    REQUESTED.load(Relaxed)
}

pub(super) fn enabled() -> bool {
    requested() && !UNAVAILABLE.load(Relaxed)
}

pub(crate) fn disable() {
    UNAVAILABLE.store(true, Relaxed);
    SNAPSHOTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    TRANSPARENCY_POOL.lock().unwrap_or_else(|e| e.into_inner()).textures.clear();
}

fn hdr_scene_color(desc: D3D12_RESOURCE_DESC) -> bool {
    desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.Format == DXGI_FORMAT_R16G16B16A16_FLOAT
        && desc.MipLevels == 1
        && desc.DepthOrArraySize == 1
        && desc.SampleDesc.Count == 1
        && !desc.Flags.contains(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
}

/// The first single HDR target with the current opaque G-buffer's depth.
/// The actual upscaler color resource is checked again before evaluation.
pub(crate) fn snapshot(list: &HostList, color: usize, depth: usize) {
    if !ready() || !wanted() || !enabled() || crate::dlss::upscaler() != crate::dlss::DLSS {
        return;
    }
    let frame = crate::frame::current();
    if !GBUF_RING.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|e| e.depth == depth && e.frame == frame) {
        return;
    }
    let (Some(source), Some(depth_tex)) = (
        crate::resource::host_resource(color as This),
        crate::resource::host_resource(depth as This),
    ) else {
        return;
    };
    // SAFETY: both textures have a live host resource.
    let (desc, depth_desc) = unsafe { (source.GetDesc(), depth_tex.GetDesc()) };
    if !hdr_scene_color(desc) || desc.Width != depth_desc.Width || desc.Height != depth_desc.Height {
        return;
    }
    let identity = source.as_raw() as usize;
    let mut snapshots = SNAPSHOTS.lock().unwrap_or_else(|e| e.into_inner());
    snapshots.retain(|entry| entry.frame == frame);
    if UNAVAILABLE.load(Relaxed) || snapshots.len() >= 4
        || snapshots.iter().any(|entry| entry.color == identity && entry.depth == depth)
    {
        return;
    }
    let Some(snapshot) = capture_texture(list, color, CaptureKind::BeforeTransparency) else { return };
    static CAPTURED: AtomicBool = AtomicBool::new(false);
    if !CAPTURED.swap(true, Relaxed) {
        tracing::info!(size = ?snapshot.size, frame, "DLSS-RR: captured pre-transparency HDR color");
    }
    snapshots.push(FrameSnapshot { color: identity, depth, frame, snapshot: Some(snapshot) });
}

pub(super) fn take(color: &ID3D12Resource, depth: This, frame: u64, render: [u32; 2]) -> Option<GuideSnapshot> {
    if !enabled() {
        return None;
    }
    // SAFETY: the upscaler's live input resource.
    let desc = unsafe { color.GetDesc() };
    if !hdr_scene_color(desc) {
        return None;
    }
    let color = color.as_raw() as usize;
    let mut snapshots = SNAPSHOTS.lock().unwrap_or_else(|e| e.into_inner());
    snapshots.retain(|entry| entry.frame == frame);
    let snapshot = snapshots.iter_mut().find(|entry| entry.color == color && entry.depth == depth as usize)?
        .snapshot.take()?;
    (u64::from(snapshot.size[0]) == desc.Width && snapshot.size[1] == desc.Height
        && snapshot.size[0] >= render[0] && snapshot.size[1] >= render[1]).then_some(snapshot)
}
