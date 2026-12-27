use super::*;

#[test]
fn web_export_filename_and_mime_type_match_export_format() {
    let md_name: String =
        build_web_export_filename("thread-7", 1_700_000_000, ExportFormat::Markdown);
    assert_eq!(md_name, "euv-agent-thread-7-1700000000.md");
    assert_eq!(
        web_export_mime_type(ExportFormat::Markdown),
        "text/markdown;charset=utf-8"
    );

    let json_name: String = build_web_export_filename("thread/bad id", 42, ExportFormat::Json);
    assert!(json_name.starts_with("euv-agent-"));
    assert!(json_name.ends_with("-42.json"));
    assert!(!json_name.contains('/'));
    assert_eq!(
        web_export_mime_type(ExportFormat::Json),
        "application/json;charset=utf-8"
    );
}

#[test]
fn web_attachment_builder_handles_image_text_and_empty_validation() {
    let png_bytes: [u8; 4] = [0x89, 0x50, 0x4E, 0x47];
    let img_att: LlmMediaAttachment =
        build_web_attachment_from_bytes("preview.png", "image/png", &png_bytes)
            .expect("image attachment");
    assert_eq!(img_att.get_filename(), "preview.png");
    assert_eq!(img_att.get_mime_type(), "image/png");
    assert!(!img_att.get_base64_data().is_empty());
    assert!(img_att.get_text_extract().is_empty());

    let code_bytes: &[u8] = b"fn main() { println!(\"ok\"); }";
    let txt_att: LlmMediaAttachment =
        build_web_attachment_from_bytes("main.rs", "", code_bytes).expect("text attachment");
    assert_eq!(txt_att.get_filename(), "main.rs");
    assert!(txt_att.get_mime_type().starts_with("text/"));
    assert!(txt_att.get_text_extract().contains("fn main()"));
    assert!(txt_att.get_base64_data().is_empty());

    let empty_err: String = build_web_attachment_from_bytes("empty.txt", "text/plain", &[])
        .expect_err("empty attachment should fail");
    assert!(!empty_err.is_empty());

    let jpg_att: LlmMediaAttachment =
        build_web_attachment_from_bytes("photo.jpg", "", &[0xFF, 0xD8, 0xFF]).expect("jpg");
    assert_eq!(jpg_att.get_mime_type(), "image/jpeg");
    let jpeg_att: LlmMediaAttachment =
        build_web_attachment_from_bytes("photo.jpeg", "", &[0xFF, 0xD8, 0xFF]).expect("jpeg");
    assert_eq!(jpeg_att.get_mime_type(), "image/jpeg");
    let webp_att: LlmMediaAttachment =
        build_web_attachment_from_bytes("shot.webp", "", b"RIFF").expect("webp");
    assert_eq!(webp_att.get_mime_type(), "image/webp");
    let gif_att: LlmMediaAttachment =
        build_web_attachment_from_bytes("anim.gif", "", b"GIF89a").expect("gif");
    assert_eq!(gif_att.get_mime_type(), "image/gif");
    let png_inferred: LlmMediaAttachment =
        build_web_attachment_from_bytes("shot.png", "", &png_bytes).expect("png inferred");
    assert_eq!(png_inferred.get_mime_type(), "image/png");

    let oct_txt: LlmMediaAttachment =
        build_web_attachment_from_bytes("   ", "application/octet-stream", b"hello utf8")
            .expect("utf8 octet stream");
    assert_eq!(oct_txt.get_filename(), "session");
    assert_eq!(oct_txt.get_mime_type(), "text/plain");
    assert_eq!(oct_txt.get_text_extract(), "hello utf8");

    let raw_bin: LlmMediaAttachment = build_web_attachment_from_bytes(
        "blob.bin",
        "application/octet-stream",
        &[0xFF, 0xFE, 0x00],
    )
    .expect("binary fallback");
    assert_eq!(raw_bin.get_mime_type(), "application/octet-stream");
    assert!(!raw_bin.get_base64_data().is_empty());

    let oversized: Vec<u8> = vec![0x41; (12 * 1024 * 1024) + 1];
    let size_err: String = build_web_attachment_from_bytes("big.bin", "", &oversized)
        .expect_err("oversized file should fail");
    assert!(size_err.contains("12 MiB"));
}

#[test]
fn web_export_filename_falls_back_for_blank_thread_id() {
    let fallback: String = build_web_export_filename("///", 99, ExportFormat::Markdown);
    assert_eq!(fallback, "euv-agent-session-99.md");
}

#[test]
fn web_remote_endpoint_and_capture_scaling_helpers_are_deterministic() {
    assert_eq!(
        build_web_remote_endpoint_url("http://127.0.0.1:47890/", "/api/v1/chat/stream"),
        "http://127.0.0.1:47890/api/v1/chat/stream"
    );
    assert_eq!(
        build_web_remote_endpoint_url("https://pc.example.com", "api/v1/pair/claim"),
        "https://pc.example.com/api/v1/pair/claim"
    );

    let summary: String = format_web_connection_test_summary("OpenAI", 145, 12);
    assert!(summary.contains("OpenAI"));
    assert!(summary.contains("145ms"));
    assert!(summary.contains("12 models"));

    assert_eq!(
        compute_web_capture_scaled_dims(1920, 1080, 1280),
        (1280, 720)
    );
    assert_eq!(compute_web_capture_scaled_dims(800, 600, 1280), (800, 600));
    assert_eq!(
        compute_web_capture_scaled_dims(1080, 1920, 1280),
        (720, 1280)
    );
    assert_eq!(compute_web_capture_scaled_dims(0, 0, 1280), (1, 1));
}

#[test]
fn web_dynamic_fetch_dedup_aborts_superseded_requests_and_drops_stale_responses() {
    let seq_counter: AtomicU64 = AtomicU64::new(0);
    let seq1: u64 = web_dynamic_fetch_next_seq(&seq_counter);
    let seq2: u64 = web_dynamic_fetch_next_seq(&seq_counter);
    let seq3: u64 = web_dynamic_fetch_next_seq(&seq_counter);
    assert_eq!(seq1, 1);
    assert_eq!(seq2, 2);
    assert_eq!(seq3, 3);
    let wrap_counter: AtomicU64 = AtomicU64::new(u64::MAX);
    let wrapped: u64 = web_dynamic_fetch_next_seq(&wrap_counter);
    assert_eq!(wrapped, 1);
    let mut active: BTreeMap<String, (u64, &'static str)> = BTreeMap::new();
    let prev_none: Option<(u64, &'static str)> =
        web_dynamic_fetch_register_slot(&mut active, "app-1:results".to_string(), seq1, "ctrl-1");
    assert!(prev_none.is_none());
    assert!(web_dynamic_fetch_is_current(&active, "app-1:results", seq1));
    let superseded: Option<(u64, &'static str)> =
        web_dynamic_fetch_register_slot(&mut active, "app-1:results".to_string(), seq2, "ctrl-2");
    assert_eq!(superseded, Some((seq1, "ctrl-1")));
    let parallel_other: Option<(u64, &'static str)> =
        web_dynamic_fetch_register_slot(&mut active, "app-1:weather".to_string(), seq3, "ctrl-3");
    assert!(parallel_other.is_none());
    assert!(!web_dynamic_fetch_is_current(
        &active,
        "app-1:results",
        seq1
    ));
    assert!(!web_dynamic_fetch_take_if_current(
        &mut active,
        "app-1:results",
        seq1
    ));
    assert!(web_dynamic_fetch_is_current(&active, "app-1:results", seq2));
    assert!(web_dynamic_fetch_take_if_current(
        &mut active,
        "app-1:results",
        seq2
    ));
    assert!(!web_dynamic_fetch_take_if_current(
        &mut active,
        "app-1:results",
        seq2
    ));
    assert!(web_dynamic_fetch_take_if_current(
        &mut active,
        "app-1:weather",
        seq3
    ));
    assert!(active.is_empty());
}
