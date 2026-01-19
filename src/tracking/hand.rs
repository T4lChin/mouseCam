//! Hand data structures and landmark definitions.

/// A 3D point with normalized coordinates (0.0 - 1.0)
#[derive(Debug, Clone, Copy, Default)]
pub struct Point3D {
    /// X coordinate (0.0 = left, 1.0 = right)
    pub x: f32,
    /// Y coordinate (0.0 = top, 1.0 = bottom)
    pub y: f32,
    /// Z coordinate (relative depth)
    pub z: f32,
}

impl Point3D {
    /// Create a new point
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Calculate 2D distance to another point (ignoring Z)
    pub fn distance_2d(&self, other: &Point3D) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }

    /// Calculate 3D distance to another point
    pub fn distance_3d(&self, other: &Point3D) -> f32 {
        ((self.x - other.x).powi(2) +
         (self.y - other.y).powi(2) +
         (self.z - other.z).powi(2)).sqrt()
    }
}

/// Hand chirality (left or right)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handedness {
    Left,
    Right,
    Unknown,
}

impl Default for Handedness {
    fn default() -> Self {
        Self::Unknown
    }
}

/// The 21 hand landmarks detected by MediaPipe
#[derive(Debug, Clone)]
pub struct HandLandmarks {
    /// The 21 landmark points
    pub points: [Point3D; 21],

    /// Left or right hand
    pub handedness: Handedness,

    /// Detection confidence (0.0 - 1.0)
    pub confidence: f32,

    /// Timestamp of detection
    pub timestamp: f64,
}

impl Default for HandLandmarks {
    fn default() -> Self {
        Self {
            points: [Point3D::default(); 21],
            handedness: Handedness::Unknown,
            confidence: 0.0,
            timestamp: 0.0,
        }
    }
}

impl HandLandmarks {
    /// Create new landmarks with the given points
    pub fn new(points: [Point3D; 21], handedness: Handedness, confidence: f32) -> Self {
        Self {
            points,
            handedness,
            confidence,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0),
        }
    }

    /// Get a specific landmark by index
    pub fn get(&self, index: usize) -> Option<&Point3D> {
        self.points.get(index)
    }

    /// Get the wrist position (landmark 0)
    pub fn wrist(&self) -> &Point3D {
        &self.points[landmark::WRIST]
    }

    /// Get the index finger tip (landmark 8)
    pub fn index_tip(&self) -> &Point3D {
        &self.points[landmark::INDEX_TIP]
    }

    /// Get the thumb tip (landmark 4)
    pub fn thumb_tip(&self) -> &Point3D {
        &self.points[landmark::THUMB_TIP]
    }

    /// Get the middle finger tip (landmark 12)
    pub fn middle_tip(&self) -> &Point3D {
        &self.points[landmark::MIDDLE_TIP]
    }
}

/// Landmark index constants for semantic access
pub mod landmark {
    // Wrist
    pub const WRIST: usize = 0;

    // Thumb (4 landmarks)
    pub const THUMB_CMC: usize = 1;
    pub const THUMB_MCP: usize = 2;
    pub const THUMB_IP: usize = 3;
    pub const THUMB_TIP: usize = 4;

    // Index finger (4 landmarks)
    pub const INDEX_MCP: usize = 5;
    pub const INDEX_PIP: usize = 6;
    pub const INDEX_DIP: usize = 7;
    pub const INDEX_TIP: usize = 8;

    // Middle finger (4 landmarks)
    pub const MIDDLE_MCP: usize = 9;
    pub const MIDDLE_PIP: usize = 10;
    pub const MIDDLE_DIP: usize = 11;
    pub const MIDDLE_TIP: usize = 12;

    // Ring finger (4 landmarks)
    pub const RING_MCP: usize = 13;
    pub const RING_PIP: usize = 14;
    pub const RING_DIP: usize = 15;
    pub const RING_TIP: usize = 16;

    // Pinky finger (4 landmarks)
    pub const PINKY_MCP: usize = 17;
    pub const PINKY_PIP: usize = 18;
    pub const PINKY_DIP: usize = 19;
    pub const PINKY_TIP: usize = 20;
}
