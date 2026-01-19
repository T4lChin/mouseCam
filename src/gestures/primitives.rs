//! Low-level gesture primitive detection functions.

use crate::tracking::{HandLandmarks, hand::landmark};

// ═══════════════════════════════════════════════════════════════════════════════
// HELPER FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// Calculate 2D distance between two landmarks
fn distance_2d(landmarks: &HandLandmarks, a: usize, b: usize) -> f32 {
    let p1 = &landmarks.points[a];
    let p2 = &landmarks.points[b];
    ((p1.x - p2.x).powi(2) + (p1.y - p2.y).powi(2)).sqrt()
}

/// Check if a finger is extended (tip above PIP)
fn is_finger_extended(landmarks: &HandLandmarks, tip: usize, pip: usize) -> bool {
    landmarks.points[tip].y < landmarks.points[pip].y
}

/// Check if a finger is folded (tip below MCP)
fn is_finger_folded(landmarks: &HandLandmarks, tip: usize, mcp: usize) -> bool {
    landmarks.points[tip].y > landmarks.points[mcp].y
}

// ═══════════════════════════════════════════════════════════════════════════════
// GESTURE PRIMITIVES
// ═══════════════════════════════════════════════════════════════════════════════

/// Check if index finger is pointing (extended) while others are folded
pub fn is_pointing(landmarks: &HandLandmarks) -> bool {
    let index_extended = is_finger_extended(landmarks, landmark::INDEX_TIP, landmark::INDEX_PIP);
    let middle_folded = is_finger_folded(landmarks, landmark::MIDDLE_TIP, landmark::MIDDLE_MCP);
    let ring_folded = is_finger_folded(landmarks, landmark::RING_TIP, landmark::RING_MCP);
    let pinky_folded = is_finger_folded(landmarks, landmark::PINKY_TIP, landmark::PINKY_MCP);

    index_extended && middle_folded && ring_folded && pinky_folded
}

/// Check if thumb and index finger are pinching
pub fn is_pinching_index(landmarks: &HandLandmarks, threshold: f32) -> bool {
    distance_2d(landmarks, landmark::THUMB_TIP, landmark::INDEX_TIP) < threshold
}

/// Check if thumb and middle finger are pinching
pub fn is_pinching_middle(landmarks: &HandLandmarks, threshold: f32) -> bool {
    distance_2d(landmarks, landmark::THUMB_TIP, landmark::MIDDLE_TIP) < threshold
}

/// Check if thumb and ring finger are pinching
pub fn is_pinching_ring(landmarks: &HandLandmarks, threshold: f32) -> bool {
    distance_2d(landmarks, landmark::THUMB_TIP, landmark::RING_TIP) < threshold
}

/// Check if hand is in a fist (all fingers folded)
pub fn is_grabbing(landmarks: &HandLandmarks) -> bool {
    let index_folded = is_finger_folded(landmarks, landmark::INDEX_TIP, landmark::INDEX_MCP);
    let middle_folded = is_finger_folded(landmarks, landmark::MIDDLE_TIP, landmark::MIDDLE_MCP);
    let ring_folded = is_finger_folded(landmarks, landmark::RING_TIP, landmark::RING_MCP);
    let pinky_folded = is_finger_folded(landmarks, landmark::PINKY_TIP, landmark::PINKY_MCP);

    // Thumb folded (tip past IP joint towards palm)
    // For right hand: thumb tip x > thumb IP x
    // This is a simplified check that works for both hands
    let thumb_folded = landmarks.points[landmark::THUMB_TIP].x > landmarks.points[landmark::THUMB_IP].x;

    index_folded && middle_folded && ring_folded && pinky_folded && thumb_folded
}

/// Check if hand is open (all fingers extended)
pub fn is_open_hand(landmarks: &HandLandmarks) -> bool {
    let index_extended = is_finger_extended(landmarks, landmark::INDEX_TIP, landmark::INDEX_PIP);
    let middle_extended = is_finger_extended(landmarks, landmark::MIDDLE_TIP, landmark::MIDDLE_PIP);
    let ring_extended = is_finger_extended(landmarks, landmark::RING_TIP, landmark::RING_PIP);
    let pinky_extended = is_finger_extended(landmarks, landmark::PINKY_TIP, landmark::PINKY_PIP);

    index_extended && middle_extended && ring_extended && pinky_extended
}

/// Check if in scroll pose (index and middle extended, others folded)
pub fn is_scroll_pose(landmarks: &HandLandmarks) -> bool {
    let index_extended = is_finger_extended(landmarks, landmark::INDEX_TIP, landmark::INDEX_PIP);
    let middle_extended = is_finger_extended(landmarks, landmark::MIDDLE_TIP, landmark::MIDDLE_PIP);
    let ring_folded = is_finger_folded(landmarks, landmark::RING_TIP, landmark::RING_MCP);
    let pinky_folded = is_finger_folded(landmarks, landmark::PINKY_TIP, landmark::PINKY_MCP);

    index_extended && middle_extended && ring_folded && pinky_folded
}

// ═══════════════════════════════════════════════════════════════════════════════
// SWIPE DETECTION (requires history)
// ═══════════════════════════════════════════════════════════════════════════════

/// Swipe direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwipeDirection {
    Left,
    Right,
}

/// Detect swipe from a history of wrist positions
///
/// # Arguments
/// * `positions` - Recent wrist positions (oldest first)
/// * `timestamps` - Corresponding timestamps
/// * `velocity_threshold` - Minimum velocity to trigger swipe
///
/// # Returns
/// Swipe direction if detected
pub fn detect_swipe(
    positions: &[(f32, f32)],  // (x, y) positions
    timestamps: &[f64],
    velocity_threshold: f32,
) -> Option<SwipeDirection> {
    if positions.len() < 2 || timestamps.len() < 2 {
        return None;
    }

    let first = positions.first()?;
    let last = positions.last()?;
    let t_first = timestamps.first()?;
    let t_last = timestamps.last()?;

    let dt = (t_last - t_first) as f32;
    if dt <= 0.0 {
        return None;
    }

    let dx = last.0 - first.0;
    let velocity_x = dx / dt;

    if velocity_x > velocity_threshold {
        // Moving right in image = swipe left (user perspective with mirror)
        Some(SwipeDirection::Left)
    } else if velocity_x < -velocity_threshold {
        // Moving left in image = swipe right (user perspective with mirror)
        Some(SwipeDirection::Right)
    } else {
        None
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracking::{Point3D, Handedness};

    fn make_landmarks(points: [(f32, f32); 21]) -> HandLandmarks {
        let points: [Point3D; 21] = points
            .iter()
            .map(|(x, y)| Point3D::new(*x, *y, 0.0))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();

        HandLandmarks::new(points, Handedness::Right, 1.0)
    }

    #[test]
    fn test_swipe_detection() {
        let positions = vec![
            (0.2, 0.5),
            (0.4, 0.5),
            (0.6, 0.5),
            (0.8, 0.5),
        ];
        let timestamps = vec![0.0, 0.033, 0.066, 0.1];

        let result = detect_swipe(&positions, &timestamps, 0.5);
        assert_eq!(result, Some(SwipeDirection::Left));
    }
}
