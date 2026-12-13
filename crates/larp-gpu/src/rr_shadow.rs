//! Live A/B control for the title's in-place spatial shadow mask filter.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static BYPASS: AtomicBool = AtomicBool::new(false);
static LOGGED: AtomicBool = AtomicBool::new(false);
const SHADOW_MASK_FILTER: &str = "0ea6fac38d096770";

pub fn ask_bypass(bypass: bool) {
    BYPASS.store(bypass, Relaxed);
}

fn active() -> bool {
    BYPASS.load(Relaxed)
        && crate::dlssrr::wanted()
        && crate::dlssrr::ready()
        && crate::dlssrr::active()
        && crate::dlss::upscaler() == crate::dlss::DLSS
}

pub(crate) fn skip_filter(hash: &str) -> bool {
    if hash != SHADOW_MASK_FILTER || !active() {
        return false;
    }
    if !LOGGED.swap(true, Relaxed) {
        tracing::info!(hash, "DLSS-RR: first shadow mask spatial filter bypass");
    }
    true
}

pub fn status() -> &'static str {
    if active() {
        "当前阴影降噪 · bypass"
    } else {
        "当前阴影降噪 · stock"
    }
}
