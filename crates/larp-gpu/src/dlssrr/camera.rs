//! Camera data read from the title's opaque reflection resolve bindings.
//! The layouts and displacement solve follow rickestrickster/larp ed7eb43.

use crate::dlssfg::ReflectionCamera;

pub(super) fn read(ray: Option<(u64, u64)>, cbv: Option<(u64, u64)>) -> Option<ReflectionCamera> {
    let (ray, ray_len) = ray?;
    let mut basis = [0; 52];
    if ray_len < basis.len() as u64 || !crate::host::read_into(ray as *const u8, &mut basis) {
        return None;
    }
    let mut previous = [0; 64];
    let has_previous = cbv.is_some_and(|(base, len)| {
        len >= 480 && base.checked_add(416).is_some_and(|at| crate::host::read_into(at as *const u8, &mut previous))
    });
    decode(&basis, has_previous.then_some(&previous))
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn f32_at(bytes: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn decode(basis: &[u8; 52], previous: Option<&[u8; 64]>) -> Option<ReflectionCamera> {
    // Srv s1+8: world ray = NDC.x * vx + NDC.y * vy + vz.
    let ray = |off| [off, off + 12, off + 24].map(|at| f64::from(f32_at(basis, at)));
    let (vx, vy, vz) = (ray(16), ray(20), ray(24));
    let (sx, sy, z) = (dot(vx, vx).sqrt(), dot(vy, vy).sqrt(), dot(vz, vz).sqrt());
    if !(0.05..6.0).contains(&sx) || !(0.05..6.0).contains(&sy) || !(0.9..1.1).contains(&z) {
        return None;
    }
    let right = vx.map(|x| x / sx);
    let up_hint = vy.map(|x| x / sy);
    if dot(right, up_hint).abs() > 0.02 {
        return None;
    }
    let mut forward = cross(right, up_hint);
    let length = dot(forward, forward).sqrt();
    forward = forward.map(|x| x / length);
    if dot(forward, vz) < 0.0 {
        forward = forward.map(|x| -x);
    }
    if dot(forward, vz) / z < 0.995 {
        return None;
    }
    let mut up = cross(forward, right);
    if dot(up, up_hint) < 0.0 {
        up = up.map(|x| -x);
    }
    let previous = previous.and_then(previous_view);
    Some(ReflectionCamera {
        right,
        up,
        back: forward.map(|x| -x),
        inverse_scale: [sx, sy],
        previous,
    })
}

fn previous_view(bytes: &[u8; 64]) -> Option<crate::dlssfg::ReflectionPrevious> {
    let clip: [[f32; 4]; 4] = std::array::from_fn(|r| std::array::from_fn(|c| f32_at(bytes, 16 * r + 4 * c)));
    if !clip.iter().flatten().all(|v| v.is_finite()) {
        return None;
    }
    // The previous clip matrix maps the current camera-relative point.
    // Solve its translation using the x, y and w equations, which contain
    // the full basis even for reversed or infinite depth projections.
    let row = |i: usize| [clip[i][0], clip[i][1], clip[i][3]].map(f64::from);
    let [a, b, c, t] = std::array::from_fn(row);
    let bc = cross(b, c);
    let det = dot(a, bc);
    if det.abs() <= 1e-6 {
        return None;
    }
    let delta = [dot(t, bc), dot(a, cross(t, c)), dot(a, cross(b, t))].map(|x| x / det);
    (dot(delta, delta) < 50.0f64.powi(2)).then_some(crate::dlssfg::ReflectionPrevious { clip, delta })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_reflection_basis_and_previous_translation() {
        let mut basis = [0; 52];
        for (offset, value) in [(16, 1.5f32), (32, 0.8), (48, 1.0)] {
            basis[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let matrix: [f32; 16] = [2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0,
            0.0, 0.0, 0.1, 1.0, 2.0, -6.0, 0.3, 3.0];
        let mut previous = [0; 64];
        for (cell, value) in previous.chunks_exact_mut(4).zip(matrix) {
            cell.copy_from_slice(&value.to_le_bytes());
        }
        let view = decode(&basis, Some(&previous)).unwrap();
        assert_eq!(view.right, [1.0, 0.0, 0.0]);
        assert_eq!(view.up, [0.0, 1.0, 0.0]);
        assert_eq!(view.back, [0.0, 0.0, -1.0]);
        assert_eq!(view.previous.unwrap().delta, [1.0, -2.0, 3.0]);
        assert!(decode(&basis, Some(&[0; 64])).unwrap().previous.is_none());
        assert!(decode(&[0; 52], None).is_none());
    }
}
