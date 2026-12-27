//! Additional anchors for the few painted sets whose structure was inspected.
//! A matching size alone does not identify a location.

pub(crate) mod arenas;
pub(crate) mod masks;
pub(crate) mod summit;

pub(super) fn rise(d: f32) -> f32 {
    if d < 6. {
        d.max(0.).powi(2) / 12.
    } else {
        d - 3.
    }
}

pub(super) fn ramp(start: f32, end: f32, x: f32) -> f32 {
    let t = ((x - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn bump(u: f32, v: f32) -> f32 {
    let r = (1.0 - u * u - v * v).max(0.0);
    r * r
}
