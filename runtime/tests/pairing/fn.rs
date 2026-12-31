use super::*;

fn verify_iso_qr_invariants(matrix: &QrCodeMatrix, expected_min_version: usize) {
    let size: usize = matrix.size();
    let version: usize = matrix.version();
    assert!(version >= expected_min_version);
    assert!(version <= QR_MAX_VERSION);
    assert_eq!(size, 21 + 4 * (version - 1));
    assert_eq!(matrix.get_modules().len(), size * size);
    let finder_origins: [(usize, usize); 3] = [(0, 0), (0, size - 7), (size - 7, 0)];
    for (top, left) in finder_origins {
        for dr in 0_usize..7_usize {
            for dc in 0_usize..7_usize {
                let dist: usize = dr.abs_diff(3).max(dc.abs_diff(3));
                let expected_dark: bool = dist != 2;
                assert_eq!(matrix.module(top + dr, left + dc), expected_dark);
            }
        }
    }
    for idx in 0..8 {
        assert!(!matrix.module(7, idx));
        assert!(!matrix.module(idx, 7));
        assert!(!matrix.module(7, size - 1 - idx));
        assert!(!matrix.module(idx, size - 8));
        assert!(!matrix.module(size - 8, idx));
        assert!(!matrix.module(size - 1 - idx, 7));
    }
    for idx in 8..(size - 8) {
        let expected_dark: bool = idx.is_multiple_of(2);
        assert_eq!(matrix.module(6, idx), expected_dark);
        assert_eq!(matrix.module(idx, 6), expected_dark);
    }
    assert!(matrix.module(4 * version + 9, 8));
    if version >= 2 {
        let center: usize = size - 7;
        for dr in -2_isize..=2_isize {
            for dc in -2_isize..=2_isize {
                let expected_dark: bool = dr.abs().max(dc.abs()) != 1;
                let row: usize = (center as isize + dr) as usize;
                let col: usize = (center as isize + dc) as usize;
                assert_eq!(matrix.module(row, col), expected_dark);
            }
        }
    }
    let mut format_a: u32 = 0;
    let mut format_b: u32 = 0;
    for bit_idx in 0_usize..15_usize {
        let (r1, c1): (usize, usize) = match bit_idx {
            0..=5 => (bit_idx, 8),
            6 => (7, 8),
            7 => (8, 8),
            8 => (8, 7),
            _ => (8, 14 - bit_idx),
        };
        if matrix.module(r1, c1) {
            format_a |= 1_u32 << bit_idx;
        }
        let (r2, c2): (usize, usize) = if bit_idx < 8 {
            (8, size - 1 - bit_idx)
        } else {
            (size - 15 + bit_idx, 8)
        };
        if matrix.module(r2, c2) {
            format_b |= 1_u32 << bit_idx;
        }
    }
    assert_eq!(format_a, format_b);
    let unmasked_fmt: u32 = format_a ^ 0x5412;
    let mut fmt_rem: u32 = unmasked_fmt;
    for shift in (0_u32..5_u32).rev() {
        if ((fmt_rem >> (shift + 10)) & 1) != 0 {
            fmt_rem ^= 0x537 << shift;
        }
    }
    assert_eq!(fmt_rem, 0);
    if version >= 7 {
        let mut ver_tr: u32 = 0;
        let mut ver_bl: u32 = 0;
        for bit_idx in 0_usize..18_usize {
            let row_off: usize = bit_idx / 3;
            let col_off: usize = size - 11 + (bit_idx % 3);
            if matrix.module(row_off, col_off) {
                ver_tr |= 1_u32 << bit_idx;
            }
            if matrix.module(col_off, row_off) {
                ver_bl |= 1_u32 << bit_idx;
            }
        }
        assert_eq!(ver_tr, ver_bl);
        assert_eq!((ver_tr >> 12) as usize, version);
        let mut ver_rem: u32 = ver_tr;
        for shift in (0_u32..6_u32).rev() {
            if ((ver_rem >> (shift + 12)) & 1) != 0 {
                ver_rem ^= 0x1F25 << shift;
            }
        }
        assert_eq!(ver_rem, 0);
    }
}

#[test]
fn qr_matrix_dimensions_finders_timing_alignment_and_dark_module_across_versions() {
    let short_qr: QrCodeMatrix = QrCodeMatrix::encode("euv-pair://v1").unwrap();
    assert_eq!(short_qr.version(), 1);
    assert_eq!(short_qr.size(), 21);
    verify_iso_qr_invariants(&short_qr, 1);
    let payload: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-workstation-001".to_string(),
        "MacBook Pro M4 Max".to_string(),
        "http://192.168.100.42:47890".to_string(),
        "abcdef0123456789abcdef0123456789".to_string(),
        "euv-agent-monorepo-workspace".to_string(),
    );
    let pair_uri: String = payload.to_pairing_uri();
    assert!(pair_uri.len() >= 150);
    let pair_qr: QrCodeMatrix = QrCodeMatrix::encode(&pair_uri).unwrap();
    verify_iso_qr_invariants(&pair_qr, 7);
    let long_payload: String = "a".repeat(320);
    let long_qr: QrCodeMatrix = QrCodeMatrix::encode(&long_payload).unwrap();
    verify_iso_qr_invariants(&long_qr, 11);
}

#[test]
fn qr_matrix_rejects_empty_and_oversized_payloads() {
    assert!(QrCodeMatrix::encode("").is_err());
    let oversized: String = "x".repeat(420);
    assert!(QrCodeMatrix::encode(&oversized).is_err());
}

#[test]
fn paired_pcs_store_atomic_persistence_and_local_helpers_work() {
    let dir: PathBuf = make_temp_dir("paired-pcs-store");
    let store_path: PathBuf = dir.join(PAIRED_PCS_FILE_NAME);
    let empty_store: PairedPcStore = QrCodeMatrix::load_paired_pcs(&store_path);
    assert!(empty_store.get_peers().is_empty());
    let mut store: PairedPcStore = PairedPcStore::default();
    let mut peer: PairedPcProfile = PairedPcProfile::new(
        "pc-home".to_string(),
        "Home Desktop".to_string(),
        "http://192.168.1.50:47890".to_string(),
        "token-secret-999".to_string(),
        "euv-agent".to_string(),
        "gpt-5.4".to_string(),
    );
    let now: u64 = AgentRuntimeEngine::current_epoch_secs();
    let _: &mut PairedPcProfile = peer.set_paired_at_epoch_secs(now);
    let _: &mut PairedPcProfile = peer.set_last_seen_epoch_secs(now);
    let _: &mut PairedPcProfile = peer.set_online(true);
    store.upsert_peer(peer);
    QrCodeMatrix::save_paired_pcs(&store_path, &store).unwrap();
    let loaded: PairedPcStore = QrCodeMatrix::load_paired_pcs(&store_path);
    assert_eq!(loaded, store);
    let mut second_peer: PairedPcProfile = PairedPcProfile::new(
        "pc-office".to_string(),
        "Office Workstation".to_string(),
        "http://192.168.1.51:47890".to_string(),
        "token-secret-777".to_string(),
        "euv".to_string(),
        "gpt-5.4".to_string(),
    );
    let _: &mut PairedPcProfile = second_peer.set_online(true);
    store.upsert_peer(second_peer);
    QrCodeMatrix::save_paired_pcs(&store_path, &store).unwrap();
    assert!(AgentConfigStore::backup_path_for(&store_path).is_file());
    #[cfg(unix)]
    {
        let mode: u32 = fs::metadata(&store_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    assert_eq!(QrCodeMatrix::load_paired_pcs(&store_path), store);
    assert!(!QrCodeMatrix::detect_local_device_name().trim().is_empty());
    if let Some(lan_ip) = detect_local_lan_ipv4() {
        assert!(!lan_ip.starts_with("198.18."));
        assert!(!lan_ip.starts_with("198.19."));
        assert!(!lan_ip.starts_with("127."));
    }
    let local_payload: PeerPairingPayload = QrCodeMatrix::build_local_pairing_payload(
        "pc-local",
        "Dev PC",
        47890,
        "tok-local-123",
        "euv-agent",
    );
    let uri: String = local_payload.to_pairing_uri();
    let parsed: PeerPairingPayload = PeerPairingPayload::from_pairing_uri(&uri).unwrap();
    assert_eq!(parsed.get_device_id(), "pc-local");
    assert!(parsed.get_endpoint_url().ends_with(":47890"));
    let qr: QrCodeMatrix = QrCodeMatrix::encode(&uri).unwrap();
    verify_iso_qr_invariants(&qr, 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn qr_matrix_encode_and_rqrr_luma_decode_roundtrip_versions_1_through_12() {
    let payloads: Vec<String> = vec![
        "euv-pair://v1?id=1".to_string(),
        "euv-pair://v1?id=dev-a&ep=http://192.168.1.50:47890&tok=abc12345".to_string(),
        format!(
            "euv-pair://v1?id=dev-v7&ep=http://192.168.100.200:47890&tok={}&ws={}",
            "k".repeat(48),
            "workspace/project/alpha/".repeat(4)
        ),
        format!(
            "euv-pair://v1?id=dev-v11&ep=http://10.0.0.99:47890&tok={}&cfg={}",
            "t".repeat(64),
            "segment_payload_".repeat(12)
        ),
    ];
    for payload in payloads.iter() {
        let qr: QrCodeMatrix = QrCodeMatrix::encode(payload).expect("encode qr payload");
        let n: usize = qr.get_size();
        let quiet: usize = 4;
        let scale: usize = 4;
        let img_side: usize = (n + quiet * 2) * scale;
        let mut luma: Vec<u8> = vec![255u8; img_side * img_side];
        for r in 0..n {
            for c in 0..n {
                if qr.module(r, c) {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let py: usize = (r + quiet) * scale + dy;
                            let px: usize = (c + quiet) * scale + dx;
                            luma[py * img_side + px] = 0u8;
                        }
                    }
                }
            }
        }
        let decoded: String = QrCodeMatrix::decode_luma_u8(img_side, img_side, &luma)
            .expect("decode encoded QR matrix");
        assert_eq!(&decoded, payload);
    }
    let big_qr: QrCodeMatrix =
        QrCodeMatrix::encode("euv-pair://v1?id=cam-downscale&ep=http://192.168.1.2:47890&tok=xyz")
            .unwrap();
    let bn: usize = big_qr.get_size();
    let bq: usize = 6;
    let bs: usize = 12;
    let bside: usize = (bn + bq * 2) * bs;
    assert!(bside >= 480);
    let mut big_luma: Vec<u8> = vec![240u8; bside * bside];
    for r in 0..bn {
        for c in 0..bn {
            if big_qr.module(r, c) {
                for dy in 0..bs {
                    for dx in 0..bs {
                        let py: usize = (r + bq) * bs + dy;
                        let px: usize = (c + bq) * bs + dx;
                        big_luma[py * bside + px] = 16u8;
                    }
                }
            }
        }
    }
    let big_decoded: String = QrCodeMatrix::decode_luma_u8(bside, bside, &big_luma).unwrap();
    assert_eq!(
        big_decoded,
        "euv-pair://v1?id=cam-downscale&ep=http://192.168.1.2:47890&tok=xyz"
    );
    assert!(QrCodeMatrix::decode_luma_u8(10, 10, &[255u8; 100]).is_none());
}
