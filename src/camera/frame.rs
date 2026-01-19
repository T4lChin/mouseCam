//! Camera frame data structures.

/// A captured camera frame
#[derive(Debug, Clone)]
pub struct CameraFrame {
    /// Raw RGB pixel data
    pub data: Vec<u8>,

    /// Frame width in pixels
    pub width: u32,

    /// Frame height in pixels
    pub height: u32,

    /// Capture timestamp (Unix epoch seconds)
    pub timestamp: f64,

    /// Frame sequence number
    pub frame_number: u64,
}

impl CameraFrame {
    /// Get the total number of pixels
    pub fn pixel_count(&self) -> usize {
        (self.width * self.height) as usize
    }

    /// Get the expected data size (RGB = 3 bytes per pixel)
    pub fn expected_size(&self) -> usize {
        self.pixel_count() * 3
    }

    /// Check if the frame data is valid
    pub fn is_valid(&self) -> bool {
        self.data.len() == self.expected_size()
    }
}
