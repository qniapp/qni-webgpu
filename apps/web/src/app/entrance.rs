use eframe::egui;

pub(crate) const ENTRANCE_DURATION_SECS: f64 = 0.34;
const ENTRANCE_OVERSHOOT: f32 = 0.9;
pub(crate) const ENTRANCE_EDGE_PAD: f32 = 24.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct EntranceMotion {
    primed: bool,
    started_at: Option<f64>,
    finished: bool,
}

impl EntranceMotion {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            primed: false,
            started_at: None,
            finished: !enabled,
        }
    }

    pub(crate) fn is_finished(&self) -> bool {
        self.finished
    }

    pub(crate) fn advance(&mut self, now: f64, skip: bool) -> f32 {
        if self.finished {
            return 1.0;
        }
        if skip {
            self.finished = true;
            return 1.0;
        }
        if !self.primed {
            self.primed = true;
            return 0.0;
        }
        let start = *self.started_at.get_or_insert(now);
        let elapsed = (now - start).max(0.0);
        if elapsed >= ENTRANCE_DURATION_SECS {
            self.finished = true;
            return 1.0;
        }
        let t = (elapsed / ENTRANCE_DURATION_SECS) as f32;
        ease_out_back_subtle(t)
    }
}

pub(crate) fn ease_out_back_subtle(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c3 = ENTRANCE_OVERSHOOT + 1.0;
    let u = t - 1.0;
    1.0 + c3 * u * u * u + ENTRANCE_OVERSHOOT * u * u
}

pub(crate) fn panel_slide_offsets(
    progress: f32,
    vertical: bool,
    palette_travel: f32,
    state_travel: f32,
) -> (f32, f32) {
    let remaining = 1.0 - progress;
    if vertical {
        (palette_travel * remaining, -state_travel * remaining)
    } else {
        (-palette_travel * remaining, state_travel * remaining)
    }
}

pub(crate) fn user_input_skips_entrance(ctx: &egui::Context) -> bool {
    ctx.input(|input| {
        input.pointer.any_pressed()
            || input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key { pressed: true, .. } | egui::Event::MouseWheel { .. }
                )
            })
    })
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn prefers_reduced_motion() -> bool {
    use wasm_bindgen::JsValue;

    let Some(window) = web_sys::window() else {
        return false;
    };
    let Ok(match_media) = js_sys::Reflect::get(&window, &JsValue::from_str("matchMedia")) else {
        return false;
    };
    let Ok(func) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(match_media) else {
        return false;
    };
    let Ok(mql) = func.call1(
        &window,
        &JsValue::from_str("(prefers-reduced-motion: reduce)"),
    ) else {
        return false;
    };
    js_sys::Reflect::get(&mql, &JsValue::from_str("matches"))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn prefers_reduced_motion() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_entrance_starts_finished() {
        let mut motion = EntranceMotion::new(false);
        assert_eq!(motion.advance(10.0, false), 1.0);
    }

    #[test]
    fn first_frame_starts_at_zero_progress() {
        let mut motion = EntranceMotion::new(true);
        assert_eq!(motion.advance(10.0, false), 0.0);
    }

    #[test]
    fn user_input_immediately_finishes_entrance() {
        let mut motion = EntranceMotion::new(true);
        let _ = motion.advance(10.0, false);
        assert_eq!(motion.advance(10.05, true), 1.0);
    }

    #[test]
    fn second_frame_starts_clock_after_initial_warmup_frame() {
        let mut motion = EntranceMotion::new(true);
        let _ = motion.advance(10.0, false);
        assert_eq!(motion.advance(12.0, false), 0.0);
    }

    #[test]
    fn entrance_finishes_at_duration_boundary() {
        let mut motion = EntranceMotion::new(true);
        let _ = motion.advance(10.0, false);
        let _ = motion.advance(11.0, false);
        assert_eq!(motion.advance(11.0 + ENTRANCE_DURATION_SECS, false), 1.0);
    }

    #[test]
    fn horizontal_slide_starts_palette_above_and_state_panel_below() {
        assert_eq!(
            panel_slide_offsets(0.0, false, 200.0, 240.0),
            (-200.0, 240.0)
        );
    }

    #[test]
    fn vertical_slide_starts_palette_below_and_state_panel_above() {
        assert_eq!(
            panel_slide_offsets(0.0, true, 120.0, 180.0),
            (120.0, -180.0)
        );
    }

    #[test]
    fn easing_overshoots_slightly_before_settling() {
        assert!(ease_out_back_subtle(0.65) > 1.0);
    }
}
