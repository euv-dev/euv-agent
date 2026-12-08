use super::*;

/// Square ISO/IEC 18004 QR Code module bitmap (`size × size`) where `true` denotes a dark module.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct QrCodeMatrix {
    /// Width and height of the QR symbol in modules (`21 + 4 * (version - 1)`).
    #[get(type(copy))]
    pub(crate) size: usize,
    /// Row-major flattened module grid of length `size * size`.
    pub(crate) modules: Vec<bool>,
}
