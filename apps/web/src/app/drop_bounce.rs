use super::GateId;

pub(crate) const DROP_BOUNCE_DURATION_SECS: f64 = 0.20;
const DROP_BOUNCE_RISE_FRACTION: f32 = 0.40;
pub(crate) const DROP_BOUNCE_PEAK_SCALE: f32 = 1.07;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GateDropBounce {
    gate_id: GateId,
    started_at: f64,
}

impl GateDropBounce {
    pub(crate) fn start(gate_id: GateId, now: f64) -> Self {
        Self {
            gate_id,
            started_at: now,
        }
    }

    pub(crate) fn scale_for(self, gate_id: GateId, now: f64) -> Option<f32> {
        if self.gate_id != gate_id {
            return None;
        }
        let elapsed = (now - self.started_at).max(0.0);
        if elapsed >= DROP_BOUNCE_DURATION_SECS {
            return None;
        }
        let t = (elapsed / DROP_BOUNCE_DURATION_SECS) as f32;
        Some(drop_bounce_scale(t))
    }
}

pub(crate) fn drop_bounce_scale(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let bump = if t < DROP_BOUNCE_RISE_FRACTION {
        let u = t / DROP_BOUNCE_RISE_FRACTION;
        1.0 - (1.0 - u) * (1.0 - u)
    } else {
        let u = (t - DROP_BOUNCE_RISE_FRACTION) / (1.0 - DROP_BOUNCE_RISE_FRACTION);
        let eased = 1.0 - (1.0 - u) * (1.0 - u);
        1.0 - eased
    };
    1.0 + (DROP_BOUNCE_PEAK_SCALE - 1.0) * bump
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounce_starts_at_unit_scale() {
        assert_eq!(drop_bounce_scale(0.0), 1.0);
    }

    #[test]
    fn bounce_reaches_subtle_peak_at_rise_boundary() {
        assert!(
            (drop_bounce_scale(DROP_BOUNCE_RISE_FRACTION) - DROP_BOUNCE_PEAK_SCALE).abs() < 1e-6
        );
    }

    #[test]
    fn bounce_settles_back_to_unit_scale() {
        assert_eq!(drop_bounce_scale(1.0), 1.0);
    }

    #[test]
    fn bounce_expires_after_duration() {
        let bounce = GateDropBounce::start(GateId::from_u32(7), 0.0);
        assert_eq!(
            bounce.scale_for(GateId::from_u32(7), DROP_BOUNCE_DURATION_SECS),
            None
        );
    }
}
