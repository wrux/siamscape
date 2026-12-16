//! Screen-space packing in logical UI pixels. Keep a speaker and their
//! name together, and limit displacement so labels stay near their owners.
use bevy_math::{Rect, Vec2};

const GAP: f32 = 4.;
const MAX_RISE: f32 = 116.;

/// Return the bottom centre of a label, or hide it if all nearby lanes
/// are occupied. Players outside the viewport never take up a lane.
pub(super) fn place(
    occupied: &mut Vec<Rect>,
    viewport: Vec2,
    anchor: Vec2,
    size: Vec2,
) -> Option<Vec2> {
    if !anchor.is_finite()
        || !size.is_finite()
        || size.min_element() <= 0.
        || !anchor.cmpge(Vec2::ZERO).all()
        || !anchor.cmple(viewport).all()
        || size.x + GAP * 2. > viewport.x
    {
        return None;
    }
    let edge = size.x * 0.5 + GAP;
    let x = anchor.x.clamp(edge, viewport.x - edge);
    let mut bottom = anchor.y.min(viewport.y - GAP);
    while bottom >= size.y + GAP && anchor.y - bottom <= MAX_RISE {
        let rect = Rect::from_center_size(Vec2::new(x, bottom - size.y * 0.5), size);
        let mut next = bottom;
        for other in occupied.iter() {
            if rect.max.x + GAP > other.min.x
                && rect.min.x < other.max.x + GAP
                && rect.max.y + GAP > other.min.y
                && rect.min.y < other.max.y + GAP
            {
                next = next.min(other.min.y - GAP);
            }
        }
        if next == bottom {
            occupied.push(rect);
            return Some(Vec2::new(x, bottom));
        }
        bottom = next;
    }
    None
}

// World names are clickable, so keep them close to their models. Reject
// distant placements without reserving a lane that another object could use.
pub(super) fn place_sign(
    occupied: &mut Vec<Rect>,
    viewport: Vec2,
    anchor: Vec2,
    size: Vec2,
) -> Option<Vec2> {
    // The top-right map frame is 224px wide with a 12px inset.
    // Its status orbs occupy the adjoining strip.
    if anchor.x + size.x * 0.5 + GAP > viewport.x - 332. && anchor.y - size.y < 236. + GAP {
        return None;
    }
    let pos = place(occupied, viewport, anchor, size)?;
    if pos.distance_squared(anchor) > 42. * 42. {
        occupied.pop();
        return None;
    }
    Some(pos)
}

#[cfg(test)]
mod tests {
    use super::*;
    const VIEW: Vec2 = Vec2::new(1200., 780.);
    const HEAD: Vec2 = Vec2::new(600., 400.);
    const NAME: Vec2 = Vec2::new(96., 20.);

    #[test]
    fn names_do_not_peek_out_from_under_the_map() {
        let mut taken = Vec::new();
        assert_eq!(
            place_sign(&mut taken, VIEW, Vec2::new(1080., 248.), NAME),
            None
        );
        assert!(taken.is_empty());
        assert!(place_sign(&mut taken, VIEW, Vec2::new(1080., 264.), NAME).is_some());
    }

    #[test]
    fn world_names_clear_quest_icons_and_yield_to_speakers() {
        let mut taken = Vec::new();
        place(&mut taken, VIEW, HEAD, Vec2::splat(30.)).unwrap();
        assert_eq!(
            place_sign(&mut taken, VIEW, HEAD, NAME),
            Some(HEAD - Vec2::Y * 34.)
        );
        let previous = taken.clone();
        assert_eq!(place_sign(&mut taken, VIEW, HEAD, NAME), None);
        assert_eq!(
            place_sign(&mut taken, VIEW, Vec2::new(1., 200.), NAME),
            None
        );
        assert_eq!(taken, previous);
        assert!(place_sign(&mut taken, VIEW, HEAD + Vec2::X * 140., NAME).is_some());
    }

    #[test]
    fn shared_tile_keeps_multiline_speech_and_names_separate() {
        let mut taken = Vec::new();
        assert_eq!(
            place(&mut taken, VIEW, HEAD, Vec2::new(250., 70.)),
            Some(HEAD)
        );
        assert_eq!(
            place(&mut taken, VIEW, HEAD, NAME),
            Some(HEAD - Vec2::Y * 74.)
        );
        assert_eq!(
            place(&mut taken, VIEW, HEAD, NAME),
            Some(HEAD - Vec2::Y * 98.)
        );
        assert_eq!(place(&mut taken, VIEW, HEAD, NAME), None);
        assert_eq!(
            place(&mut taken, VIEW, HEAD + Vec2::X * 200., NAME),
            Some(HEAD + Vec2::X * 200.)
        );
        assert_eq!(taken.len(), 4);
    }

    #[test]
    fn offscreen_or_unmeasured_labels_never_reserve_space() {
        let mut taken = Vec::new();
        for at in [Vec2::ZERO, Vec2::NAN, Vec2::new(-1., 400.), VIEW + Vec2::Y] {
            assert!(place(&mut taken, VIEW, at, NAME).is_none());
        }
        assert!(place(&mut taken, VIEW, HEAD, Vec2::ZERO).is_none());
        assert!(taken.is_empty());
        assert_eq!(
            place(&mut taken, VIEW, Vec2::new(1., 200.), NAME)
                .unwrap()
                .x,
            52.
        );
        assert_eq!(
            place(&mut taken, VIEW, VIEW, NAME).unwrap(),
            Vec2::new(1148., 776.)
        );
    }
}
