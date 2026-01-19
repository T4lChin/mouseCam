//! ML detection pipeline for hand tracking.

pub mod pipeline;
pub mod palm_detector;
pub mod hand_landmark;
pub mod onnx;
pub mod preprocess;

pub use pipeline::DetectionPipeline;
