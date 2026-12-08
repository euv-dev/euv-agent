use super::*;

/// Physical or logical camera lens orientation supported for live chat video capture and flipping.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraFacing {
    /// User-facing / selfie / built-in front camera.
    #[default]
    Front,
    /// Environment-facing / rear / secondary external camera.
    Back,
}

/// Active live multimodal visual capture source.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VisionCaptureSource {
    /// Live camera lens stream (front or back).
    #[default]
    Camera,
    /// Live desktop or mobile screen share stream.
    Screen,
}
