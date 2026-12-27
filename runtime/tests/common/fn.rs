use super::*;

static TEMP_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

pub(crate) fn make_temp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = TEMP_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let dir: PathBuf = env::temp_dir().join(format!("euv-agent-test-{prefix}-{pid}-{seq}"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub(crate) fn init_sample_git_repo(repo_dir: &Path) {
    let _: Output = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["config", "user.name", "Test Bot"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    fs::write(repo_dir.join("README.md"), "# Sample Repo\n").unwrap();
    let _: Output = Command::new("git")
        .args(["add", "."])
        .current_dir(repo_dir)
        .output()
        .unwrap();
    let _: Output = Command::new("git")
        .args(["commit", "--no-verify", "-m", "initial commit"])
        .current_dir(repo_dir)
        .output()
        .unwrap();
}

pub(crate) fn drain_http_request(stream: &mut TcpStream) -> String {
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let header_str: String = String::from_utf8_lossy(&raw[..end_idx]).to_string();
            for line in header_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end_idx) = header_end
            && raw.len() >= end_idx.saturating_add(content_len)
        {
            break;
        }
    }
    String::from_utf8_lossy(&raw).into_owned()
}
