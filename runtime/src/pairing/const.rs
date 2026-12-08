/// Persistent paired PCs JSON filename stored inside `~/.euv-agent/`.
pub const PAIRED_PCS_FILE_NAME: &str = "paired_pcs.json";

/// Fallback local PC display name when hostname environment variables are unset.
pub const DEFAULT_LOCAL_PC_NAME: &str = "My PC";

/// Maximum ISO/IEC 18004 QR version supported by the pure-Rust pairing QR encoder.
pub const QR_MAX_VERSION: usize = 12;

/// Error returned when encoding an empty byte slice into a QR matrix.
pub const ERR_QR_DATA_EMPTY: &str = "QR code payload cannot be empty";

/// Error returned when payload exceeds Version 12 Level L byte-mode capacity.
pub const ERR_QR_DATA_TOO_LONG: &str = "QR code payload exceeds Version 12 byte-mode capacity";

/// Temporary file extension used during atomic paired PCs store writes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PAIRED_PCS_TMP_EXT: &str = "json.tmp";

/// Owner-only Unix permission mode (`0600`) applied to `paired_pcs.json` because it stores pairing tokens.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const PAIRED_PCS_UNIX_MODE: u32 = 0o600;

/// Environment variable consulted first for Unix hostnames.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_HOSTNAME: &str = "HOSTNAME";

/// Environment variable consulted for Windows hostnames.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_COMPUTERNAME: &str = "COMPUTERNAME";

/// Secondary Unix shell environment variable carrying the local hostname.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_HOST: &str = "HOST";

/// Unspecified wildcard UDP bind address used for non-sending LAN route discovery.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const UDP_PROBE_BIND_ADDR: &str = "0.0.0.0:0";

/// Remote target addresses probed via non-sending UDP `connect` to discover the physical LAN IPv4 address (prioritizing mDNS multicast to bypass VPN/TUN fake-IP interfaces).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const UDP_LAN_PROBE_TARGETS: [&str; 5] = [
    "224.0.0.251:5353",
    "192.168.0.1:80",
    "10.0.0.1:80",
    "8.8.8.8:80",
    "1.1.1.1:80",
];

/// Loopback IPv4 fallback used when no non-loopback LAN interface is active.
pub(crate) const LOCAL_LOOPBACK_IPV4: &str = "127.0.0.1";

/// GF(256) primitive polynomial (`x^8 + x^4 + x^3 + x^2 + 1`) defined by ISO/IEC 18004.
pub(crate) const QR_GF_POLY: u16 = 0x11D;

/// Alternating QR byte-mode pad codeword 0.
pub(crate) const QR_PAD_BYTE_0: u8 = 0xEC;

/// Alternating QR byte-mode pad codeword 1.
pub(crate) const QR_PAD_BYTE_1: u8 = 0x11;

/// BCH(15, 5) generator polynomial for QR format information.
pub(crate) const QR_FORMAT_BCH_POLY: u32 = 0x537;

/// ISO/IEC 18004 XOR mask applied to 15-bit format information.
pub(crate) const QR_FORMAT_XOR_MASK: u32 = 0x5412;

/// BCH(18, 6) generator polynomial for QR version information (Versions 7..=40).
pub(crate) const QR_VERSION_BCH_POLY: u32 = 0x1F25;

/// 2-bit format indicator for Error Correction Level L (~7% recovery).
pub(crate) const QR_ECC_FORMAT_BITS_L: u32 = 0b01;

/// 2-bit format indicator for Error Correction Level M (~15% recovery).
pub(crate) const QR_ECC_FORMAT_BITS_M: u32 = 0b00;

/// Finder-like horizontal/vertical 11-module penalty pattern A (`10111010000`).
pub(crate) const QR_PENALTY_FINDER_A: [bool; 11] = [
    true, false, true, true, true, false, true, false, false, false, false,
];

/// Finder-like horizontal/vertical 11-module penalty pattern B (`00001011101`).
pub(crate) const QR_PENALTY_FINDER_B: [bool; 11] = [
    false, false, false, false, true, false, true, true, true, false, true,
];

/// ISO/IEC 18004 Table 9 Level L block geometry `(ecc_per_block, g1_blocks, g1_data, g2_blocks, g2_data)` for Versions 1..=12.
pub(crate) const QR_TABLE_L: [(usize, usize, usize, usize, usize); 12] = [
    (7, 1, 19, 0, 0),
    (10, 1, 34, 0, 0),
    (15, 1, 55, 0, 0),
    (20, 1, 80, 0, 0),
    (26, 1, 108, 0, 0),
    (18, 2, 68, 0, 0),
    (20, 2, 78, 0, 0),
    (24, 2, 97, 0, 0),
    (30, 2, 116, 0, 0),
    (18, 2, 68, 2, 69),
    (20, 4, 81, 0, 0),
    (24, 2, 92, 2, 93),
];

/// ISO/IEC 18004 Table 9 Level M block geometry `(ecc_per_block, g1_blocks, g1_data, g2_blocks, g2_data)` for Versions 1..=12.
pub(crate) const QR_TABLE_M: [(usize, usize, usize, usize, usize); 12] = [
    (10, 1, 16, 0, 0),
    (16, 1, 28, 0, 0),
    (26, 1, 44, 0, 0),
    (18, 2, 32, 0, 0),
    (24, 2, 43, 0, 0),
    (16, 4, 27, 0, 0),
    (18, 4, 31, 0, 0),
    (22, 2, 38, 2, 39),
    (22, 3, 36, 2, 37),
    (26, 4, 43, 1, 44),
    (30, 1, 50, 4, 51),
    (22, 6, 36, 2, 37),
];

/// ISO/IEC 18004 Annex E alignment pattern center coordinates for Versions 1..=12.
pub(crate) const QR_ALIGNMENT_CENTERS: [&[usize]; 12] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
    &[6, 30, 54],
    &[6, 32, 58],
];

/// ISO/IEC 18004 remainder zero-bit counts appended after interleaved codewords for Versions 1..=12.
pub(crate) const QR_REMAINDER_BITS: [usize; 12] = [0, 7, 7, 7, 7, 7, 0, 0, 0, 0, 0, 0];
