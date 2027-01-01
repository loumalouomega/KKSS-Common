//! Signed areas of many closed rings at once.

#[derive(Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AreaError {
    Coordinates = 1,
    Offsets = 2,
    ShortRing = 3,
    Overflow = 4,
    Capacity = 5,
}

/// Twice the algebraic area of each implicitly closed ring. Offsets count
/// vertices, starting at zero and ending one past the last vertex.
pub fn signed_double_areas(xy: &[f64], offsets: &[u32]) -> Result<Vec<f64>, AreaError> {
    if !xy.len().is_multiple_of(2) || !xy.iter().all(|v| v.is_finite()) {
        return Err(AreaError::Coordinates);
    }
    if offsets.first() != Some(&0)
        || offsets.last().copied().map(|n| n as usize) != Some(xy.len() / 2)
        || offsets.windows(2).any(|w| w[0] > w[1])
    {
        return Err(AreaError::Offsets);
    }
    let mut areas = Vec::new();
    areas
        .try_reserve_exact(offsets.len() - 1)
        .map_err(|_| AreaError::Capacity)?;
    for pair in offsets.windows(2) {
        let ring = &xy[2 * pair[0] as usize..2 * pair[1] as usize];
        if ring.len() < 6 {
            return Err(AreaError::ShortRing);
        }
        let mut area = 0.0;
        for i in (0..ring.len()).step_by(2) {
            let j = (i + 2) % ring.len();
            area += ring[i] * ring[j + 1] - ring[j] * ring[i + 1];
        }
        if !area.is_finite() {
            return Err(AreaError::Overflow);
        }
        areas.push(area);
    }
    Ok(areas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winding_and_invalid_ranges() {
        let xy = [0., 0., 4., 0., 0., 2., 0., 2., 4., 0., 0., 0.];
        assert_eq!(signed_double_areas(&xy, &[0, 3, 6]).unwrap(), [8., -8.]);
        assert_eq!(
            signed_double_areas(&xy, &[0, u32::MAX, 6]),
            Err(AreaError::Offsets)
        );
        assert_eq!(
            signed_double_areas(&xy, &[0, 4, 6]),
            Err(AreaError::ShortRing)
        );
        assert_eq!(signed_double_areas(&[], &[]), Err(AreaError::Offsets));
        assert!(signed_double_areas(&[], &[0]).unwrap().is_empty());
    }
}
