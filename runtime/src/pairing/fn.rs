use super::*;

/// Encodes a UTF-8 string (such as an `euv-pair://v1?...` pairing URI) into a scannable ISO/IEC 18004 QR Code matrix.
///
/// # Arguments
///
/// - `&str` - UTF-8 payload to encode into Byte-Mode QR modules.
///
/// # Returns
///
/// - `Result<QrCodeMatrix, String>` - Standards-compliant QR module matrix or capacity error.
pub fn encode_qr_matrix(data: &str) -> Result<QrCodeMatrix, String> {
    let raw: &[u8] = data.as_bytes();
    if raw.is_empty() {
        return Err(ERR_QR_DATA_EMPTY.to_string());
    }
    if let Ok(matrix) = encode_qr_matrix_with_level(raw, true) {
        return Ok(matrix);
    }
    encode_qr_matrix_with_level(raw, false)
}

/// Encodes raw bytes into a standards-compliant ISO/IEC 18004 Byte-Mode QR Code matrix at Level M (`true`) or Level L (`false`).
///
/// # Arguments
///
/// - `&[u8]` - Raw byte payload to encode.
/// - `bool` - `true` for Error Correction Level M (~15%), `false` for Level L (~7%).
///
/// # Returns
///
/// - `Result<QrCodeMatrix, String>` - Encoded QR Code matrix or capacity error.
pub fn encode_qr_matrix_with_level(
    data: &[u8],
    level_medium: bool,
) -> Result<QrCodeMatrix, String> {
    if data.is_empty() {
        return Err(ERR_QR_DATA_EMPTY.to_string());
    }
    let table: &[(usize, usize, usize, usize, usize); 12] = if level_medium {
        &QR_TABLE_M
    } else {
        &QR_TABLE_L
    };
    let version: usize = select_qr_version(data.len(), table)?;
    let spec: (usize, usize, usize, usize, usize) = table[version - 1];
    let data_codewords: Vec<u8> = build_byte_mode_codewords(data, version, spec);
    let final_bits: Vec<bool> = build_interleaved_bitstream(&data_codewords, version, spec);
    let size: usize = 17 + 4 * version;
    let mut base_modules: Vec<bool> = vec![false; size * size];
    let mut is_function: Vec<bool> = vec![false; size * size];
    draw_qr_function_patterns(version, size, &mut base_modules, &mut is_function);
    place_qr_data_bits(size, &final_bits, &is_function, &mut base_modules);
    let ecc_format_bits: u32 = if level_medium {
        QR_ECC_FORMAT_BITS_M
    } else {
        QR_ECC_FORMAT_BITS_L
    };
    let mut best_modules: Vec<bool> = Vec::new();
    let mut best_penalty: usize = usize::MAX;
    for mask_id in 0_u32..8_u32 {
        let mut candidate: Vec<bool> = base_modules.clone();
        apply_qr_mask(size, mask_id, &is_function, &mut candidate);
        draw_qr_format_bits(size, ecc_format_bits, mask_id, &mut candidate);
        let penalty: usize = evaluate_qr_penalty(size, &candidate);
        if penalty < best_penalty {
            best_penalty = penalty;
            best_modules = candidate;
        }
    }
    Ok(QrCodeMatrix::new(size, best_modules))
}

/// Selects the smallest ISO/IEC 18004 QR version (`1..=12`) able to hold `byte_len` bytes in Byte Mode.
///
/// # Arguments
///
/// - `usize` - Payload byte length.
/// - `&[(usize, usize, usize, usize, usize); 12]` - Version capacity table for the chosen ECC level.
///
/// # Returns
///
/// - `Result<usize, String>` - Selected QR version (`1..=12`) or capacity error.
fn select_qr_version(
    byte_len: usize,
    table: &[(usize, usize, usize, usize, usize); 12],
) -> Result<usize, String> {
    for (idx, row) in table.iter().enumerate() {
        let version: usize = idx + 1;
        let (_ecc, g1_blocks, g1_data, g2_blocks, g2_data): (usize, usize, usize, usize, usize) =
            *row;
        let total_data_bytes: usize = g1_blocks * g1_data + g2_blocks * g2_data;
        let header_bits: usize = if version <= 9 { 12 } else { 20 };
        let required_bits: usize = header_bits + byte_len.saturating_mul(8);
        if required_bits <= total_data_bytes.saturating_mul(8) {
            return Ok(version);
        }
    }
    Err(ERR_QR_DATA_TOO_LONG.to_string())
}

/// Appends the `bit_count` least significant bits of `value` MSB-first onto `out`.
///
/// # Arguments
///
/// - `&mut Vec<bool>` - Target bit buffer.
/// - `u32` - Source integer value.
/// - `usize` - Number of bits to emit.
fn push_bits_msb(out: &mut Vec<bool>, value: u32, bit_count: usize) {
    for shift in (0..bit_count).rev() {
        out.push(((value >> shift) & 1) != 0);
    }
}

/// Builds Byte-Mode data codewords with terminator, byte alignment padding, and `0xEC`/`0x11` fill bytes.
///
/// # Arguments
///
/// - `&[u8]` - Input payload bytes.
/// - `usize` - Selected QR version (`1..=12`).
/// - `(usize, usize, usize, usize, usize)` - Version block geometry tuple.
///
/// # Returns
///
/// - `Vec<u8>` - Complete padded data codeword sequence.
fn build_byte_mode_codewords(
    data: &[u8],
    version: usize,
    spec: (usize, usize, usize, usize, usize),
) -> Vec<u8> {
    let (_ecc, g1_blocks, g1_data, g2_blocks, g2_data): (usize, usize, usize, usize, usize) = spec;
    let total_data_bytes: usize = g1_blocks * g1_data + g2_blocks * g2_data;
    let total_data_bits: usize = total_data_bytes * 8;
    let mut bits: Vec<bool> = Vec::with_capacity(total_data_bits);
    push_bits_msb(&mut bits, 0b0100, 4);
    let count_bits: usize = if version <= 9 { 8 } else { 16 };
    push_bits_msb(&mut bits, data.len() as u32, count_bits);
    for byte in data {
        push_bits_msb(&mut bits, u32::from(*byte), 8);
    }
    let terminator_len: usize = total_data_bits.saturating_sub(bits.len()).min(4);
    bits.resize(bits.len() + terminator_len, false);
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }
    let mut codewords: Vec<u8> = Vec::with_capacity(total_data_bytes);
    for chunk in bits.chunks(8) {
        let mut byte_val: u8 = 0;
        for bit in chunk {
            byte_val = (byte_val << 1) | u8::from(*bit);
        }
        codewords.push(byte_val);
    }
    let mut pad_toggle: bool = false;
    while codewords.len() < total_data_bytes {
        codewords.push(if pad_toggle {
            QR_PAD_BYTE_1
        } else {
            QR_PAD_BYTE_0
        });
        pad_toggle = !pad_toggle;
    }
    codewords
}

/// Multiplies two elements in GF(256) modulo `0x11D`.
///
/// # Arguments
///
/// - `u8` - Left operand in GF(256).
/// - `u8` - Right operand in GF(256).
///
/// # Returns
///
/// - `u8` - Product in GF(256).
#[must_use]
fn qr_gf_mul(left: u8, right: u8) -> u8 {
    let mut a: u16 = u16::from(left);
    let mut b: u8 = right;
    let mut acc: u16 = 0;
    for _ in 0..8 {
        if (b & 1) != 0 {
            acc ^= a;
        }
        a <<= 1;
        if (a & 0x100) != 0 {
            a ^= QR_GF_POLY;
        }
        b >>= 1;
    }
    acc as u8
}

/// Computes the Reed-Solomon generator polynomial of degree `ecc_len` over GF(256).
///
/// # Arguments
///
/// - `usize` - Number of ECC codewords per block.
///
/// # Returns
///
/// - `Vec<u8>` - Monic generator polynomial coefficients from highest to lowest degree.
fn rs_generator_poly(ecc_len: usize) -> Vec<u8> {
    let mut poly: Vec<u8> = vec![1_u8];
    let mut root: u8 = 1_u8;
    for _ in 0..ecc_len {
        let mut next: Vec<u8> = vec![0_u8; poly.len() + 1];
        for idx in 0..poly.len() {
            next[idx] ^= poly[idx];
            next[idx + 1] ^= qr_gf_mul(poly[idx], root);
        }
        poly = next;
        root = qr_gf_mul(root, 2);
    }
    poly
}

/// Computes `ecc_len` Reed-Solomon error correction codewords for a single data block.
///
/// # Arguments
///
/// - `&[u8]` - Data codewords for one RS block.
/// - `&[u8]` - Precomputed RS generator polynomial of length `ecc_len + 1`.
///
/// # Returns
///
/// - `Vec<u8>` - Systematic RS remainder bytes of length `ecc_len`.
fn rs_compute_ecc(block: &[u8], generator: &[u8]) -> Vec<u8> {
    let ecc_len: usize = generator.len().saturating_sub(1);
    let mut rem: Vec<u8> = vec![0_u8; ecc_len];
    for byte in block {
        let factor: u8 = *byte ^ rem[0];
        for idx in 0..ecc_len.saturating_sub(1) {
            rem[idx] = rem[idx + 1];
        }
        if let Some(last) = rem.last_mut() {
            *last = 0;
        }
        for idx in 0..ecc_len {
            rem[idx] ^= qr_gf_mul(generator[idx + 1], factor);
        }
    }
    rem
}

/// Splits data into RS blocks, computes ECC codewords, interleaves all blocks, and appends remainder zero bits.
///
/// # Arguments
///
/// - `&[u8]` - Padded Byte-Mode data codewords.
/// - `usize` - Selected QR version (`1..=12`).
/// - `(usize, usize, usize, usize, usize)` - Version block geometry tuple.
///
/// # Returns
///
/// - `Vec<bool>` - Final interleaved bitstream ready for zigzag matrix placement.
fn build_interleaved_bitstream(
    data_codewords: &[u8],
    version: usize,
    spec: (usize, usize, usize, usize, usize),
) -> Vec<bool> {
    let (ecc_len, g1_blocks, g1_data, g2_blocks, g2_data): (usize, usize, usize, usize, usize) =
        spec;
    let total_blocks: usize = g1_blocks + g2_blocks;
    let generator: Vec<u8> = rs_generator_poly(ecc_len);
    let mut data_blocks: Vec<Vec<u8>> = Vec::with_capacity(total_blocks);
    let mut ecc_blocks: Vec<Vec<u8>> = Vec::with_capacity(total_blocks);
    let mut offset: usize = 0;
    for _ in 0..g1_blocks {
        let slice: &[u8] = &data_codewords[offset..offset + g1_data];
        offset += g1_data;
        ecc_blocks.push(rs_compute_ecc(slice, &generator));
        data_blocks.push(slice.to_vec());
    }
    for _ in 0..g2_blocks {
        let slice: &[u8] = &data_codewords[offset..offset + g2_data];
        offset += g2_data;
        ecc_blocks.push(rs_compute_ecc(slice, &generator));
        data_blocks.push(slice.to_vec());
    }
    let max_data_len: usize = g1_data.max(g2_data);
    let mut interleaved: Vec<u8> =
        Vec::with_capacity(data_codewords.len() + total_blocks * ecc_len);
    for col in 0..max_data_len {
        for block in &data_blocks {
            if let Some(byte) = block.get(col) {
                interleaved.push(*byte);
            }
        }
    }
    for col in 0..ecc_len {
        for ecc in &ecc_blocks {
            if let Some(byte) = ecc.get(col) {
                interleaved.push(*byte);
            }
        }
    }
    let rem_bits: usize = QR_REMAINDER_BITS[version - 1];
    let mut bits: Vec<bool> = Vec::with_capacity(interleaved.len() * 8 + rem_bits);
    for byte in interleaved {
        push_bits_msb(&mut bits, u32::from(byte), 8);
    }
    bits.resize(bits.len() + rem_bits, false);
    bits
}

/// Sets a function module at `(row, col)` and marks it reserved against data placement and masking.
///
/// # Arguments
///
/// - `usize` - Matrix side length.
/// - `usize` - Row index.
/// - `usize` - Column index.
/// - `bool` - Dark (`true`) or light (`false`) module color.
/// - `&mut [bool]` - Mutable module bitmap.
/// - `&mut [bool]` - Mutable function-pattern mask bitmap.
fn set_qr_function_module(
    size: usize,
    row: usize,
    col: usize,
    dark: bool,
    modules: &mut [bool],
    is_function: &mut [bool],
) {
    let idx: usize = row * size + col;
    modules[idx] = dark;
    is_function[idx] = true;
}

/// Draws one 7×7 finder pattern with its 1-module white separator anchored at `(top, left)`.
///
/// # Arguments
///
/// - `usize` - Matrix side length.
/// - `isize` - Top-left finder row.
/// - `isize` - Top-left finder column.
/// - `&mut [bool]` - Mutable module bitmap.
/// - `&mut [bool]` - Mutable function-pattern mask bitmap.
fn draw_qr_finder_pattern(
    size: usize,
    top: isize,
    left: isize,
    modules: &mut [bool],
    is_function: &mut [bool],
) {
    let dim_i: isize = size as isize;
    for dr in -1_isize..=7_isize {
        for dc in -1_isize..=7_isize {
            let rr: isize = top + dr;
            let cc: isize = left + dc;
            if rr < 0 || rr >= dim_i {
                continue;
            }
            if cc < 0 || cc >= dim_i {
                continue;
            }
            let dist: isize = (dr - 3).abs().max((dc - 3).abs());
            let dark: bool = dist <= 3 && dist != 2;
            set_qr_function_module(size, rr as usize, cc as usize, dark, modules, is_function);
        }
    }
}

/// Draws all ISO/IEC 18004 function patterns (finders, separators, timing, alignment, dark module, format reserve, and V>=7 version info).
///
/// # Arguments
///
/// - `usize` - QR version (`1..=12`).
/// - `usize` - Matrix side length.
/// - `&mut [bool]` - Mutable module bitmap.
/// - `&mut [bool]` - Mutable function-pattern mask bitmap.
fn draw_qr_function_patterns(
    version: usize,
    size: usize,
    modules: &mut [bool],
    is_function: &mut [bool],
) {
    let edge: isize = (size - 7) as isize;
    draw_qr_finder_pattern(size, 0, 0, modules, is_function);
    draw_qr_finder_pattern(size, 0, edge, modules, is_function);
    draw_qr_finder_pattern(size, edge, 0, modules, is_function);
    for idx in 8..(size - 8) {
        let dark: bool = idx.is_multiple_of(2);
        set_qr_function_module(size, 6, idx, dark, modules, is_function);
        set_qr_function_module(size, idx, 6, dark, modules, is_function);
    }
    let centers: &[usize] = QR_ALIGNMENT_CENTERS[version - 1];
    for cr in centers {
        for cc in centers {
            if is_function[*cr * size + *cc] {
                continue;
            }
            for dr in -2_isize..=2_isize {
                for dc in -2_isize..=2_isize {
                    let dist: isize = dr.abs().max(dc.abs());
                    let dark: bool = dist != 1;
                    let rr: usize = (*cr as isize + dr) as usize;
                    let cc_pos: usize = (*cc as isize + dc) as usize;
                    set_qr_function_module(size, rr, cc_pos, dark, modules, is_function);
                }
            }
        }
    }
    for idx in 0..9 {
        if idx != 6 {
            set_qr_function_module(size, 8, idx, false, modules, is_function);
            set_qr_function_module(size, idx, 8, false, modules, is_function);
        }
    }
    for idx in (size - 8)..size {
        set_qr_function_module(size, 8, idx, false, modules, is_function);
    }
    for idx in (size - 7)..size {
        set_qr_function_module(size, idx, 8, false, modules, is_function);
    }
    set_qr_function_module(size, 4 * version + 9, 8, true, modules, is_function);
    if version >= 7 {
        let ver_bits: u32 = compute_qr_version_bits(version as u32);
        for bit_idx in 0_usize..18_usize {
            let dark: bool = ((ver_bits >> bit_idx) & 1) != 0;
            let row_off: usize = bit_idx / 3;
            let col_off: usize = size - 11 + (bit_idx % 3);
            set_qr_function_module(size, row_off, col_off, dark, modules, is_function);
            set_qr_function_module(size, col_off, row_off, dark, modules, is_function);
        }
    }
}

/// Computes the 18-bit BCH(18, 6) version information codeword for Versions 7..=40.
///
/// # Arguments
///
/// - `u32` - QR version number (`7..=12`).
///
/// # Returns
///
/// - `u32` - 18-bit encoded version information word.
#[must_use]
fn compute_qr_version_bits(version: u32) -> u32 {
    let mut rem: u32 = version << 12;
    for shift in (0_u32..6_u32).rev() {
        if ((rem >> (shift + 12)) & 1) != 0 {
            rem ^= QR_VERSION_BCH_POLY << shift;
        }
    }
    (version << 12) | rem
}

/// Computes the 15-bit BCH(15, 5) masked format information word for an `(ecc_format_bits, mask_id)` pair.
///
/// # Arguments
///
/// - `u32` - 2-bit ISO/IEC 18004 ECC level indicator.
/// - `u32` - 3-bit mask pattern identifier (`0..8`).
///
/// # Returns
///
/// - `u32` - 15-bit XOR-masked format word.
#[must_use]
fn compute_qr_format_bits(ecc_format_bits: u32, mask_id: u32) -> u32 {
    let data: u32 = (ecc_format_bits << 3) | (mask_id & 0b111);
    let mut rem: u32 = data << 10;
    for shift in (0_u32..5_u32).rev() {
        if ((rem >> (shift + 10)) & 1) != 0 {
            rem ^= QR_FORMAT_BCH_POLY << shift;
        }
    }
    ((data << 10) | rem) ^ QR_FORMAT_XOR_MASK
}

/// Writes both ISO/IEC 18004 Figure 25 copies of the 15-bit format information word into `modules`.
///
/// # Arguments
///
/// - `usize` - Matrix side length.
/// - `u32` - 2-bit ECC level indicator.
/// - `u32` - 3-bit mask identifier (`0..8`).
/// - `&mut [bool]` - Mutable module bitmap.
fn draw_qr_format_bits(size: usize, ecc_format_bits: u32, mask_id: u32, modules: &mut [bool]) {
    let bits: u32 = compute_qr_format_bits(ecc_format_bits, mask_id);
    for bit_idx in 0_usize..15_usize {
        let dark: bool = ((bits >> bit_idx) & 1) != 0;
        let (r1, c1): (usize, usize) = match bit_idx {
            0..=5 => (bit_idx, 8),
            6 => (7, 8),
            7 => (8, 8),
            8 => (8, 7),
            _ => (8, 14 - bit_idx),
        };
        modules[r1 * size + c1] = dark;
        let (r2, c2): (usize, usize) = if bit_idx < 8 {
            (8, size - 1 - bit_idx)
        } else {
            (size - 15 + bit_idx, 8)
        };
        modules[r2 * size + c2] = dark;
    }
}

/// Places interleaved data and ECC bits along the standard 2-column zigzag path skipping column 6 and function modules.
///
/// # Arguments
///
/// - `usize` - Matrix side length.
/// - `&[bool]` - Final interleaved bitstream.
/// - `&[bool]` - Function-pattern reservation mask.
/// - `&mut [bool]` - Mutable module bitmap receiving data modules.
fn place_qr_data_bits(size: usize, bits: &[bool], is_function: &[bool], modules: &mut [bool]) {
    let mut bit_idx: usize = 0;
    let mut upward: bool = true;
    let mut right: usize = size - 1;
    loop {
        if right == 6 {
            right = 5;
        }
        for vert in 0..size {
            let row: usize = if upward { size - 1 - vert } else { vert };
            for col_off in 0..2 {
                let col: usize = right - col_off;
                let cell: usize = row * size + col;
                if !is_function[cell] {
                    modules[cell] = bits.get(bit_idx).copied().unwrap_or(false);
                    bit_idx += 1;
                }
            }
        }
        upward = !upward;
        if right < 2 {
            break;
        }
        right -= 2;
    }
}

/// Applies one of the 8 ISO/IEC 18004 data mask patterns to all non-function modules.
///
/// # Arguments
///
/// - `usize` - Matrix side length.
/// - `u32` - Mask pattern identifier (`0..8`).
/// - `&[bool]` - Function-pattern reservation mask.
/// - `&mut [bool]` - Mutable module bitmap to mask in place.
fn apply_qr_mask(size: usize, mask_id: u32, is_function: &[bool], modules: &mut [bool]) {
    for row in 0..size {
        for col in 0..size {
            let cell: usize = row * size + col;
            if is_function[cell] {
                continue;
            }
            let invert: bool = match mask_id {
                0 => (row + col).is_multiple_of(2),
                1 => row.is_multiple_of(2),
                2 => col.is_multiple_of(3),
                3 => (row + col).is_multiple_of(3),
                4 => ((row / 2) + (col / 3)).is_multiple_of(2),
                5 => ((row * col) % 2) + ((row * col) % 3) == 0,
                6 => (((row * col) % 2) + ((row * col) % 3)).is_multiple_of(2),
                _ => (((row + col) % 2) + ((row * col) % 3)).is_multiple_of(2),
            };
            if invert {
                modules[cell] = !modules[cell];
            }
        }
    }
}

/// Evaluates ISO/IEC 18004 mask penalty score (N1 run-length + N2 2×2 blocks + N3 finder-like + N4 dark balance).
///
/// # Arguments
///
/// - `usize` - Matrix side length.
/// - `&[bool]` - Masked module bitmap including format information.
///
/// # Returns
///
/// - `usize` - Total penalty score (lower is better).
#[must_use]
fn evaluate_qr_penalty(size: usize, modules: &[bool]) -> usize {
    let mut penalty: usize = 0;
    for row in 0..size {
        let mut run_color: bool = modules[row * size];
        let mut run_len: usize = 1;
        for col in 1..size {
            let color: bool = modules[row * size + col];
            if color == run_color {
                run_len += 1;
            } else {
                if run_len >= 5 {
                    penalty += 3 + (run_len - 5);
                }
                run_color = color;
                run_len = 1;
            }
        }
        if run_len >= 5 {
            penalty += 3 + (run_len - 5);
        }
    }
    for col in 0..size {
        let mut run_color: bool = modules[col];
        let mut run_len: usize = 1;
        for row in 1..size {
            let color: bool = modules[row * size + col];
            if color == run_color {
                run_len += 1;
            } else {
                if run_len >= 5 {
                    penalty += 3 + (run_len - 5);
                }
                run_color = color;
                run_len = 1;
            }
        }
        if run_len >= 5 {
            penalty += 3 + (run_len - 5);
        }
    }
    for row in 0..(size - 1) {
        for col in 0..(size - 1) {
            let a: bool = modules[row * size + col];
            if a == modules[row * size + col + 1]
                && a == modules[(row + 1) * size + col]
                && a == modules[(row + 1) * size + col + 1]
            {
                penalty += 3;
            }
        }
    }
    for row in 0..size {
        for col in 0..=size.saturating_sub(11) {
            let slice: &[bool] = &modules[(row * size + col)..(row * size + col + 11)];
            if slice == QR_PENALTY_FINDER_A || slice == QR_PENALTY_FINDER_B {
                penalty += 40;
            }
        }
    }
    for col in 0..size {
        for row in 0..=size.saturating_sub(11) {
            let mut match_a: bool = true;
            let mut match_b: bool = true;
            for offset in 0..11 {
                let bit: bool = modules[(row + offset) * size + col];
                if bit != QR_PENALTY_FINDER_A[offset] {
                    match_a = false;
                }
                if bit != QR_PENALTY_FINDER_B[offset] {
                    match_b = false;
                }
            }
            if match_a || match_b {
                penalty += 40;
            }
        }
    }
    let dark_count: usize = modules.iter().filter(|bit: &&bool| **bit).count();
    let total: usize = size * size;
    let dark_pct: usize = (dark_count * 100) / total.max(1);
    let diff: usize = dark_pct.abs_diff(50);
    penalty + (diff / 5) * 10
}

/// Returns `true` when `ipv4` is a reachable non-loopback, non-link-local, non-VPN-fake-IP (`198.18.0.0/15`) host address.
///
/// # Arguments
///
/// - `Ipv4Addr` - Candidate local interface IPv4 address.
///
/// # Returns
///
/// - `bool` - `true` when suitable for LAN pairing endpoints.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn is_usable_lan_ipv4(ipv4: Ipv4Addr) -> bool {
    let octets: [u8; 4] = ipv4.octets();
    let is_tun_benchmark: bool = octets[0] == 198 && (octets[1] == 18 || octets[1] == 19);
    !ipv4.is_loopback()
        && !ipv4.is_unspecified()
        && !ipv4.is_link_local()
        && !ipv4.is_multicast()
        && !ipv4.is_broadcast()
        && !is_tun_benchmark
}

/// Detects the primary physical LAN IPv4 address via non-sending UDP socket route probes (`0` packets transmitted), preferring RFC 1918 LAN interfaces and filtering out VPN/TUN fake-IP (`198.18.0.0/15`) adapters.
///
/// # Returns
///
/// - `Option<String>` - Reachable LAN IPv4 string (for example `"192.168.1.42"`), or `None` when offline or on WebAssembly.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn detect_local_lan_ipv4() -> Option<String> {
    let mut fallback_ip: Option<String> = None;
    for target in UDP_LAN_PROBE_TARGETS {
        let Ok(socket) = UdpSocket::bind(UDP_PROBE_BIND_ADDR) else {
            continue;
        };
        if socket.connect(target).is_err() {
            continue;
        }
        if let Ok(local_addr) = socket.local_addr()
            && let IpAddr::V4(ipv4) = local_addr.ip()
            && is_usable_lan_ipv4(ipv4)
        {
            if ipv4.is_private() {
                return Some(ipv4.to_string());
            }
            if fallback_ip.is_none() {
                fallback_ip = Some(ipv4.to_string());
            }
        }
    }
    fallback_ip
}

/// Returns `None` on WebAssembly where native UDP routing probes are unavailable.
///
/// # Returns
///
/// - `Option<String>` - Always `None` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn detect_local_lan_ipv4() -> Option<String> {
    None
}

/// Detects a friendly local host device name from environment variables with `"My PC"` fallback.
///
/// # Returns
///
/// - `String` - Non-empty local host display name.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn detect_local_device_name() -> String {
    for key in [ENV_VAR_HOSTNAME, ENV_VAR_COMPUTERNAME, ENV_VAR_HOST] {
        if let Ok(raw) = env::var(key) {
            let trimmed: &str = raw.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    DEFAULT_LOCAL_PC_NAME.to_string()
}

/// Returns the default `"My PC"` device label on WebAssembly targets.
///
/// # Returns
///
/// - `String` - Default PC display name.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn detect_local_device_name() -> String {
    DEFAULT_LOCAL_PC_NAME.to_string()
}

/// Builds a LAN-reachable [`PeerPairingPayload`] for a local PC bridge listening on `bound_port`.
///
/// # Arguments
///
/// - `&str` - Stable local PC device identifier.
/// - `&str` - Human-readable PC display name (empty falls back to `detect_local_device_name()`).
/// - `u16` - Bound TCP listening port of [`PeerBridgeServer`].
/// - `&str` - Shared pairing bearer token.
/// - `&str` - Active workspace display name.
///
/// # Returns
///
/// - `PeerPairingPayload` - Populated QR-ready pairing payload using detected LAN IPv4 or loopback fallback.
#[must_use]
pub fn build_local_pairing_payload(
    device_id: &str,
    device_name: &str,
    bound_port: u16,
    token: &str,
    workspace_name: &str,
) -> PeerPairingPayload {
    let host_ip: String =
        detect_local_lan_ipv4().unwrap_or_else(|| LOCAL_LOOPBACK_IPV4.to_string());
    let endpoint_url: String = format!("{HTTP_SCHEME_PREFIX}{host_ip}:{bound_port}");
    let resolved_name: String = if device_name.trim().is_empty() {
        detect_local_device_name()
    } else {
        device_name.trim().to_string()
    };
    PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        device_id.trim().to_string(),
        resolved_name,
        endpoint_url,
        token.trim().to_string(),
        workspace_name.trim().to_string(),
    )
}

/// Returns the current Unix epoch timestamp in seconds (`0` on WebAssembly).
///
/// # Returns
///
/// - `u64` - Whole seconds elapsed since `UNIX_EPOCH`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn current_pairing_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|dur: Duration| dur.as_secs())
        .unwrap_or(0)
}

/// Returns `0` on WebAssembly where `SystemTime::now` is unavailable.
///
/// # Returns
///
/// - `u64` - Always `0` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn current_pairing_epoch_secs() -> u64 {
    0
}

/// Returns the default persistent paired PCs store path (`~/.euv-agent/paired_pcs.json`).
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON store path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_paired_pcs_path() -> PathBuf {
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(PAIRED_PCS_FILE_NAME);
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return PathBuf::from(profile)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(PAIRED_PCS_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(PAIRED_PCS_FILE_NAME)
}

/// Returns the relative fallback paired PCs store path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative `paired_pcs.json` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn default_paired_pcs_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(PAIRED_PCS_FILE_NAME)
}

/// Loads persisted paired PC profiles from `path`, returning an empty store when absent or unreadable.
///
/// # Arguments
///
/// - `&Path` - Path to `paired_pcs.json`.
///
/// # Returns
///
/// - `PairedPcStore` - Loaded paired PC store.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn load_paired_pcs(path: &Path) -> PairedPcStore {
    let Ok(raw) = fs::read_to_string(path) else {
        return PairedPcStore::default();
    };
    let mut store: PairedPcStore = from_str::<PairedPcStore>(&raw).unwrap_or_default();
    if store.get_version() == 0 {
        let _: &mut PairedPcStore = store.set_version(PAIRED_PC_STORE_VERSION);
    }
    store
}

/// Returns an empty paired PC store stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored store path on WebAssembly.
///
/// # Returns
///
/// - `PairedPcStore` - Empty paired PC store.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn load_paired_pcs(path: &Path) -> PairedPcStore {
    let _: &Path = path;
    PairedPcStore::default()
}

/// Atomically persists `store` to `path` with owner-only `0o600` permissions on Unix platforms.
///
/// # Arguments
///
/// - `&Path` - Destination `paired_pcs.json` path.
/// - `&PairedPcStore` - Paired PC store payload to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable atomic rename or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_paired_pcs(path: &Path, store: &PairedPcStore) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create paired PCs dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize paired PCs failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(PAIRED_PCS_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp paired PCs failed: {err}"))?;
    #[cfg(unix)]
    {
        let perms: Permissions = Permissions::from_mode(PAIRED_PCS_UNIX_MODE);
        let _: Result<(), io::Error> = fs::set_permissions(&tmp_path, perms);
    }
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit paired PCs failed: {err}"))?;
    #[cfg(unix)]
    {
        let perms: Permissions = Permissions::from_mode(PAIRED_PCS_UNIX_MODE);
        let _: Result<(), io::Error> = fs::set_permissions(path, perms);
    }
    Ok(())
}

/// No-op paired PC store persistence stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored destination path on WebAssembly.
/// - `&PairedPcStore` - Ignored store on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub fn save_paired_pcs(path: &Path, store: &PairedPcStore) -> Result<(), String> {
    let _: (&Path, &PairedPcStore) = (path, store);
    Ok(())
}
