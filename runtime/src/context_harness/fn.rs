use super::*;

/// Computes a deterministic lowercase 40-hex-character FIPS 180-4 SHA-1 digest over `input.trim().as_bytes()`.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 text whose trimmed body is hashed for duplicate rule detection.
///
/// # Returns
///
/// - `String` - Lowercase 40-character hexadecimal SHA-1 digest.
#[must_use]
pub(crate) fn sha1_hex_trimmed(input: &str) -> String {
    let bytes: &[u8] = input.trim().as_bytes();
    let bit_len: u64 = (bytes.len() as u64).saturating_mul(8);
    let mut padded: Vec<u8> = Vec::with_capacity(bytes.len() + 72);
    padded.extend_from_slice(bytes);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;
    for chunk in padded.as_chunks::<64>().0 {
        let mut w: [u32; 80] = [0; 80];
        for (i, slot) in w.iter_mut().enumerate().take(16) {
            let off: usize = i * 4;
            *slot =
                u32::from_be_bytes([chunk[off], chunk[off + 1], chunk[off + 2], chunk[off + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let mut a: u32 = h0;
        let mut b: u32 = h1;
        let mut c: u32 = h2;
        let mut d: u32 = h3;
        let mut e: u32 = h4;
        for (i, &word) in w.iter().enumerate() {
            let (f, k): (u32, u32) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp: u32 = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }
    format!("{h0:08x}{h1:08x}{h2:08x}{h3:08x}{h4:08x}")
}

/// Walks upward from `start_dir` to locate the enclosing Git repository root (`.git` directory or file).
///
/// # Arguments
///
/// - `&Path` - Starting directory inside a workspace.
///
/// # Returns
///
/// - `Option<PathBuf>` - Enclosing Git repository root when found.
#[must_use]
pub(crate) fn find_harness_git_repo_root(start_dir: &Path) -> Option<PathBuf> {
    let mut cursor: Option<&Path> = Some(start_dir);
    while let Some(dir) = cursor {
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
        cursor = dir.parent();
    }
    None
}

/// Collects broad-to-narrow directories from `outer_root` down to `inner_dir` (inclusive).
///
/// # Arguments
///
/// - `&Path` - Outer boundary directory (git root or workspace root).
/// - `&Path` - Target inner directory.
///
/// # Returns
///
/// - `Vec<PathBuf>` - Ordered list of ancestor directories from broadest to most specific.
#[must_use]
pub(crate) fn collect_broad_to_narrow_dirs(outer_root: &Path, inner_dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let rel_opt: Option<&Path> = inner_dir.strip_prefix(outer_root).ok();
    if let Some(rel) = rel_opt {
        let mut cur: PathBuf = outer_root.to_path_buf();
        dirs.push(cur.clone());
        for comp in rel.components() {
            if let Component::Normal(seg) = comp {
                cur.push(seg);
                dirs.push(cur.clone());
            }
        }
    } else {
        dirs.push(inner_dir.to_path_buf());
    }
    dirs
}

/// Collects candidate instruction file paths (`AGENTS.md`, `CLAUDE.md`, `AGENTS.local.md`, `CLAUDE.local.md`) in `dir`.
///
/// # Arguments
///
/// - `&Path` - Directory to inspect.
///
/// # Returns
///
/// - `Vec<PathBuf>` - Ordered candidate paths present on disk.
#[must_use]
pub(crate) fn find_instruction_files_in_dir(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for name in HARNESS_INSTRUCTION_PRIMARY_FILES
        .iter()
        .chain(HARNESS_INSTRUCTION_LOCAL_FILES.iter())
    {
        let candidate: PathBuf = dir.join(name);
        if candidate.is_file() {
            found.push(candidate);
        }
    }
    found
}

/// Returns `true` when `tool_name` is a structured file tool eligible to trigger progressive instruction discovery.
///
/// # Arguments
///
/// - `&str` - Executed tool name.
///
/// # Returns
///
/// - `bool` - `true` for `read_file`, `write_file`, and `edit_file`; `false` for shell or other tools.
#[must_use]
pub(crate) fn is_harness_file_discovery_tool(tool_name: &str) -> bool {
    HARNESS_FILE_DISCOVERY_TOOLS.contains(&tool_name)
}

/// Formats a concise 1-line clip of `text` up to `max_chars` Unicode scalars for deterministic fallback summaries.
///
/// # Arguments
///
/// - `&str` - Source text slice.
/// - `usize` - Maximum Unicode scalar length.
///
/// # Returns
///
/// - `String` - Single-line bounded excerpt.
#[must_use]
pub(crate) fn clip_single_line(text: &str, max_chars: usize) -> String {
    let compact: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    let count: usize = compact.chars().count();
    if count <= max_chars {
        return compact;
    }
    let byte_end: usize = compact
        .char_indices()
        .nth(max_chars)
        .map(|(idx, _): (usize, char)| idx)
        .unwrap_or(compact.len());
    format!("{}...", &compact[..byte_end])
}
