use super::*;

/// Module query and geometry helpers for [`QrCodeMatrix`].
impl QrCodeMatrix {
    /// Returns the side length of the square QR symbol in modules.
    ///
    /// # Returns
    ///
    /// - `usize` - Matrix width and height (`21 + 4 * (version - 1)`).
    #[must_use]
    pub fn size(&self) -> usize {
        self.get_size()
    }

    /// Returns whether the module at `(row, col)` is dark (`true`) or light (`false`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based row coordinate (`0..size`).
    /// - `usize` - Zero-based column coordinate (`0..size`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for a dark module, `false` for a light or out-of-bounds coordinate.
    #[must_use]
    pub fn module(&self, row: usize, col: usize) -> bool {
        let dim: usize = self.get_size();
        if row >= dim || col >= dim {
            return false;
        }
        self.get_modules()
            .get(row * dim + col)
            .copied()
            .unwrap_or(false)
    }

    /// Returns the ISO/IEC 18004 symbol version (`1..=12`) derived from matrix dimensions.
    ///
    /// # Returns
    ///
    /// - `usize` - QR version number, or `0` for an empty matrix.
    #[must_use]
    pub fn version(&self) -> usize {
        let dim: usize = self.get_size();
        if dim < 21 {
            return 0;
        }
        (dim - 17) / 4
    }
}
