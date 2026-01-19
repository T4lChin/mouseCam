//! Complete detection pipeline: Palm Detection → Hand Landmark.

use crate::tracking::HandLandmarks;
use crate::camera::CameraFrame;
use anyhow::Result;

/// Detection pipeline that chains palm detection and hand landmark models
pub struct DetectionPipeline {
    // TODO: ONNX sessions for both models
}

impl DetectionPipeline {
    /// Create a new detection pipeline
    ///
    /// # Arguments
    /// * `palm_model_path` - Path to palm detection ONNX model
    /// * `landmark_model_path` - Path to hand landmark ONNX model
    pub fn new(_palm_model_path: &str, _landmark_model_path: &str) -> Result<Self> {
        // TODO: Load ONNX models with CoreML execution provider
        Ok(Self {})
    }

    /// Detect hand landmarks in a camera frame
    ///
    /// Returns `None` if no hand is detected
    pub fn detect(&self, _frame: &CameraFrame) -> Result<Option<HandLandmarks>> {
        // TODO: Implement detection pipeline
        // 1. Preprocess image for palm detector
        // 2. Run palm detection
        // 3. If palm found, crop and preprocess for landmark model
        // 4. Run hand landmark detection
        // 5. Return 21 landmarks
        Ok(None)
    }
}
