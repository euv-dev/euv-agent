use super::*;

#[test]
fn tool_call_card_collapses_multiline_shell_script_to_single_line() {
    let multiline_cmd: &str = "$ df -h /\nprintf '\\n-- cache directories --\\n'\nfor d in \"$HOME/Library/Caches\" \"$HOME/.cache\"\ndo\n  if [ -d \"$d\" ]\n  then\n    du -sh \"$d\" 2>/dev/null\n  fi\ndone";
    let mut rec: AgentCallRecord = AgentCallRecord::new(
        "call-multiline-1".to_string(),
        AgentCallCategory::ToolCall,
        "plugin".to_string(),
        "run_command".to_string(),
        json!({
            "command": multiline_cmd,
        })
        .to_string(),
        AgentCallStatus::Failed,
    );
    let _: &mut AgentCallRecord = rec.set_timestamp("18:54:10".to_string());
    let display_target: String = format_call_record_display_target(&rec);
    assert!(!display_target.contains('\n'));
    assert!(!display_target.contains('\r'));
    assert!(display_target.contains("df -h /"));
    let (verb, detail): (String, String) = split_call_verb_and_detail(&rec);
    assert_eq!(verb, "run_command");
    assert!(!detail.is_empty());
    assert!(!detail.contains('\n'));
    assert!(!detail.contains('\r'));
    assert!(detail.chars().count() <= CHAT_CALL_HEADER_DETAIL_MAX_CHARS.saturating_add(2));
    let cjk_collapsed: String =
        collapse_single_line_summary("第一行中文\n第二行中文\r\n第三行中文", 8);
    assert!(!cjk_collapsed.contains('\n'));
    assert!(cjk_collapsed.ends_with('…'));
}

#[test]
fn multimedia_attachments_preserve_video_audio_pdf_and_binary_without_mojibake() {
    let root: PathBuf = make_app_temp_dir("media-attachments-types");
    let mp4_path: PathBuf = root.join("screen_demo.mp4");
    let mp4_bytes: Vec<u8> = vec![0x00, 0x00, 0x00, 0x18, b'f', b't', b'y', b'p', 0xFF, 0xFE];
    fs::write(&mp4_path, &mp4_bytes).unwrap();
    let mp4_att: LlmMediaAttachment = read_attachment_from_path(&mp4_path).unwrap();
    assert_eq!(mp4_att.get_mime_type(), "video/mp4");
    assert!(mp4_att.is_video());
    assert!(!mp4_att.is_image());
    assert_eq!(mp4_att.media_badge_label(), "VID");
    assert!(!mp4_att.get_base64_data().is_empty());
    assert!(!mp4_att.get_text_extract().contains('\u{FFFD}'));
    assert!(mp4_att.get_text_extract().contains("screen_demo.mp4"));
    assert!(mp4_att.get_text_extract().contains("video/mp4"));
    let mp3_path: PathBuf = root.join("voice_note.mp3");
    fs::write(&mp3_path, [0x49u8, 0x44, 0x33, 0x03, 0x00, 0xFF]).unwrap();
    let mp3_att: LlmMediaAttachment = read_attachment_from_path(&mp3_path).unwrap();
    assert_eq!(mp3_att.get_mime_type(), "audio/mpeg");
    assert!(mp3_att.is_audio());
    assert_eq!(mp3_att.media_badge_label(), "AUD");
    assert!(!mp3_att.get_base64_data().is_empty());
    let pdf_path: PathBuf = root.join("architecture.pdf");
    fs::write(&pdf_path, b"%PDF-1.7\n\xE2\xE3\xCF\xD3\n").unwrap();
    let pdf_att: LlmMediaAttachment = read_attachment_from_path(&pdf_path).unwrap();
    assert_eq!(pdf_att.get_mime_type(), "application/pdf");
    assert!(pdf_att.is_pdf());
    assert_eq!(pdf_att.media_badge_label(), "PDF");
    assert!(!pdf_att.get_base64_data().is_empty());
    let raw_bin_path: PathBuf = root.join("payload.dat");
    fs::write(&raw_bin_path, [0x00u8, 0xFF, 0xFE, 0x80, 0x01]).unwrap();
    let bin_att: LlmMediaAttachment = read_attachment_from_path(&raw_bin_path).unwrap();
    assert_eq!(bin_att.get_mime_type(), "application/octet-stream");
    assert!(!bin_att.get_text_extract().contains('\u{FFFD}'));
    let large_video_bytes: Vec<u8> = vec![0x00u8; MAX_ATTACHMENT_BINARY_INLINE_BYTES + 16];
    let large_video_att: LlmMediaAttachment = build_attachment_from_bytes(
        "long_recording.mov",
        "video/quicktime",
        &large_video_bytes,
        Some(&root.join("long_recording.mov")),
    )
    .unwrap();
    assert_eq!(large_video_att.get_mime_type(), "video/quicktime");
    assert!(large_video_att.is_video());
    assert!(large_video_att.get_base64_data().is_empty());
    assert!(
        large_video_att
            .get_text_extract()
            .contains("long_recording.mov")
    );
    let web_video: LlmMediaAttachment =
        build_web_attachment_from_bytes_localized(AppLocale::En, "clip.mp4", "", &mp4_bytes)
            .unwrap();
    assert_eq!(web_video.get_mime_type(), "video/mp4");
    assert!(web_video.is_video());
    assert!(!web_video.get_base64_data().is_empty());
    assert!(!web_video.get_text_extract().contains('\u{FFFD}'));
    let web_pdf: LlmMediaAttachment = build_web_attachment_from_bytes_localized(
        AppLocale::En,
        "manual.pdf",
        "",
        b"%PDF-1.7\n\xFF\xFE",
    )
    .unwrap();
    assert_eq!(web_pdf.get_mime_type(), "application/pdf");
    assert!(web_pdf.is_pdf());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn parse_clipboard_file_uri_list_decodes_spaces_and_utf8_paths() {
    let raw: &str = "# copied files\r\nfile:///tmp/demo%20clip.mp4\r\nfile://localhost/tmp/%E6%B5%8B%E8%AF%95%20%E5%9B%BE.png\n\nhttps://example.com/ignored\n";
    let parsed: Vec<PathBuf> = parse_clipboard_file_uri_list(raw);
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0], PathBuf::from("/tmp/demo clip.mp4"));
    assert_eq!(parsed[1], PathBuf::from("/tmp/测试 图.png"));
}

#[test]
fn attach_file_from_bytes_caches_pasted_media_and_stages_attachment() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("paste-bytes-home");
    let ws: PathBuf = make_app_temp_dir("paste-bytes-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.open_attach_file_sheet();
    assert!(state.is_layer_visible(OverlayLayer::AttachModal));
    let png_bytes: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x01];
    let img_att: LlmMediaAttachment = state
        .attach_file_from_bytes("clipboard.png", "image/png", &png_bytes)
        .unwrap();
    assert!(img_att.is_image());
    assert!(!state.is_layer_visible(OverlayLayer::AttachModal));
    let video_bytes: Vec<u8> = vec![0x00, 0x00, 0x00, 0x18, b'f', b't', b'y', b'p', 0x01, 0x02];
    let vid_att: LlmMediaAttachment = state
        .attach_file_from_bytes("pasted_video.mp4", "video/mp4", &video_bytes)
        .unwrap();
    assert!(vid_att.is_video());
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 2);
    let pasted_dir: PathBuf = state
        .active_persistent_data_dir()
        .join(PASTED_MEDIA_CACHE_SUBDIR);
    assert!(pasted_dir.is_dir());
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn external_file_drop_creates_thread_outside_chat_and_reuses_thread_in_chat() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("file-drop-home");
    let ws: PathBuf = make_app_temp_dir("file-drop-ws");
    seed_sample_workspace(&ws);
    let photo_path: PathBuf = ws.join("drop_photo.png");
    let video_path: PathBuf = ws.join("drop_clip.mp4");
    let pdf_path: PathBuf = ws.join("drop_spec.pdf");
    fs::write(
        &photo_path,
        [0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
    )
    .unwrap();
    fs::write(
        &video_path,
        [0x00u8, 0x00, 0x00, 0x18, b'f', b't', b'y', b'p'],
    )
    .unwrap();
    fs::write(&pdf_path, b"%PDF-1.7\nbody").unwrap();
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let initial_thread_id: String = state.get_active_thread_id().get_untracked();
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    assert!(!state.is_currently_in_chat_session());
    let staged_outside: usize =
        state.handle_external_file_drop(&[photo_path.clone(), video_path.clone()]);
    assert_eq!(staged_outside, 2);
    let new_thread_id: String = state.get_active_thread_id().get_untracked();
    assert_ne!(new_thread_id, initial_thread_id);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked().as_str(),
        VIEW_ID_CORE_CHAT
    );
    assert!(state.is_currently_in_chat_session());
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 2);
    assert!(state.get_chat_messages().get_untracked().is_empty());
    state.submit_user_input("");
    assert!(state.get_pending_attachments().get_untracked().is_empty());
    let after_direct_send: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(!after_direct_send.is_empty());
    assert_eq!(after_direct_send[0].get_role(), ChatRole::User);
    assert_eq!(after_direct_send[0].get_attachments().len(), 2);
    let staged_in_chat: usize = state.handle_external_file_drop(slice::from_ref(&pdf_path));
    assert_eq!(staged_in_chat, 1);
    assert_eq!(state.get_active_thread_id().get_untracked(), new_thread_id);
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 1);
    state.submit_user_input("Summarize this spec");
    assert!(state.get_pending_attachments().get_untracked().is_empty());
    let msgs_with_text: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let user_msg: &ChatMessageData = msgs_with_text
        .iter()
        .rev()
        .find(|m: &&ChatMessageData| m.get_role() == ChatRole::User)
        .unwrap();
    assert_eq!(user_msg.get_content(), "Summarize this spec");
    assert_eq!(user_msg.get_attachments().len(), 1);
    assert_eq!(user_msg.get_attachments()[0].get_name(), "drop_spec.pdf");
    state.push_overlay(OverlayLayer::SettingsModal);
    assert!(!state.is_currently_in_chat_session());
    let staged_from_settings: usize = state.handle_external_file_drop(&[photo_path]);
    assert_eq!(staged_from_settings, 1);
    assert!(!state.is_layer_visible(OverlayLayer::SettingsModal));
    assert_ne!(state.get_active_thread_id().get_untracked(), new_thread_id);
    assert!(state.is_currently_in_chat_session());
    assert_eq!(state.handle_external_file_drop(&[]), 0);
    assert_eq!(
        state.handle_external_file_drop(&[ws.join("nonexistent_drop.mp4")]),
        0
    );
    assert_eq!(state.handle_external_dropped_attachments(Vec::new()), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn clipboard_media_payload_and_linux_target_decoders_cover_all_branches() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("paste-payload-home");
    let ws: PathBuf = make_app_temp_dir("paste-payload-ws");
    seed_sample_workspace(&ws);
    let clip_video: PathBuf = ws.join("clip.webm");
    let clip_audio: PathBuf = ws.join("sound.wav");
    fs::write(&clip_video, [0x1Au8, 0x45, 0xDF, 0xA3]).unwrap();
    fs::write(&clip_audio, b"RIFF\x00\x00\x00\x00WAVE").unwrap();
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    assert!(!state.try_paste_clipboard_media_payload(NativeClipboardMedia::None));
    assert!(!state.try_paste_clipboard_media_payload(NativeClipboardMedia::Files(Vec::new())));
    assert!(
        state.try_paste_clipboard_media_payload(NativeClipboardMedia::Files(vec![
            clip_video.clone()
        ]))
    );
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 1);
    assert!(
        state.try_paste_clipboard_media_payload(NativeClipboardMedia::Files(vec![
            clip_video, clip_audio
        ]))
    );
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 3);
    assert!(
        state.try_paste_clipboard_media_payload(NativeClipboardMedia::Files(vec![
            ws.join("missing.png")
        ]))
    );
    assert!(
        state.try_paste_clipboard_media_payload(NativeClipboardMedia::Binary {
            filename: "pasted.png".to_string(),
            mime_type: "image/png".to_string(),
            bytes: vec![0x89u8, b'P', b'N', b'G'],
        })
    );
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 4);
    assert!(
        state.try_paste_clipboard_media_payload(NativeClipboardMedia::Binary {
            filename: "huge.png".to_string(),
            mime_type: "image/png".to_string(),
            bytes: vec![0x89u8; MAX_ATTACHMENT_IMAGE_BYTES + 1],
        })
    );
    let live_probe: NativeClipboardMedia = read_native_clipboard_media();
    assert!(matches!(
        live_probe,
        NativeClipboardMedia::None
            | NativeClipboardMedia::Files(_)
            | NativeClipboardMedia::Binary { .. }
    ));
    assert_eq!(
        select_linux_clipboard_mime_and_name("text/plain\ntext/uri-list\nimage/png\n"),
        Some(("text/uri-list", ""))
    );
    assert_eq!(
        select_linux_clipboard_mime_and_name("text/plain\nimage/png\n"),
        Some(("image/png", "pasted-image.png"))
    );
    assert_eq!(
        select_linux_clipboard_mime_and_name("text/plain\nimage/jpeg\n"),
        Some(("image/jpeg", "pasted-image.jpg"))
    );
    assert_eq!(
        select_linux_clipboard_mime_and_name("text/plain\nimage/webp\n"),
        Some(("image/webp", "pasted-image.webp"))
    );
    assert_eq!(select_linux_clipboard_mime_and_name("text/plain\n"), None);
    assert_eq!(
        decode_linux_clipboard_payload("image/png", "pasted-image.png", Vec::new()),
        NativeClipboardMedia::None
    );
    assert_eq!(
        decode_linux_clipboard_payload(
            "text/uri-list",
            "",
            b"file:///tmp/hello%20world.mp4\n".to_vec()
        ),
        NativeClipboardMedia::Files(vec![PathBuf::from("/tmp/hello world.mp4")])
    );
    assert_eq!(
        decode_linux_clipboard_payload("text/uri-list", "", b"https://example.com\n".to_vec()),
        NativeClipboardMedia::None
    );
    assert_eq!(
        decode_linux_clipboard_payload("image/png", "pasted-image.png", vec![1u8, 2u8, 3u8]),
        NativeClipboardMedia::Binary {
            filename: "pasted-image.png".to_string(),
            mime_type: "image/png".to_string(),
            bytes: vec![1u8, 2u8, 3u8],
        }
    );
    assert_eq!(
        infer_attachment_mime_and_kind("x", "video/mp4"),
        ("video/mp4".to_string(), AttachmentMediaKind::Video)
    );
    assert_eq!(
        infer_attachment_mime_and_kind("x", "audio/wav"),
        ("audio/wav".to_string(), AttachmentMediaKind::Audio)
    );
    assert_eq!(
        infer_attachment_mime_and_kind("x", "application/pdf"),
        ("application/pdf".to_string(), AttachmentMediaKind::Pdf)
    );
    assert_eq!(
        infer_attachment_mime_and_kind("x", "application/json"),
        ("application/json".to_string(), AttachmentMediaKind::Text)
    );
    assert_eq!(
        infer_attachment_mime_and_kind("x", "application/x-custom"),
        (
            "application/x-custom".to_string(),
            AttachmentMediaKind::Binary
        )
    );
    for (name, expected_mime, expected_kind) in [
        ("a.bmp", "image/bmp", AttachmentMediaKind::Image),
        ("a.avif", "image/avif", AttachmentMediaKind::Image),
        ("a.svg", "image/svg+xml", AttachmentMediaKind::Image),
        ("a.mov", "video/quicktime", AttachmentMediaKind::Video),
        ("a.webm", "video/webm", AttachmentMediaKind::Video),
        ("a.mkv", "video/x-matroska", AttachmentMediaKind::Video),
        ("a.avi", "video/x-msvideo", AttachmentMediaKind::Video),
        ("a.m4v", "video/mp4", AttachmentMediaKind::Video),
        ("a.m4a", "audio/mp4", AttachmentMediaKind::Audio),
        ("a.ogg", "audio/ogg", AttachmentMediaKind::Audio),
        ("a.flac", "audio/flac", AttachmentMediaKind::Audio),
        ("a.aac", "audio/aac", AttachmentMediaKind::Audio),
        (
            "a.zip",
            "application/octet-stream",
            AttachmentMediaKind::Binary,
        ),
        (
            "a.wasm",
            "application/octet-stream",
            AttachmentMediaKind::Binary,
        ),
        ("a.txt", "text/plain", AttachmentMediaKind::Text),
    ] {
        let (mime, kind): (&'static str, AttachmentMediaKind) =
            detect_attachment_mime_and_kind(Path::new(name));
        assert_eq!(mime, expected_mime);
        assert_eq!(kind, expected_kind);
    }
    let empty_name_att: LlmMediaAttachment =
        build_attachment_from_bytes("   ", "", b"", None).unwrap();
    assert_eq!(empty_name_att.get_filename(), DEFAULT_ATTACHMENT_FILENAME);
    let long_utf8_text: String = "你好世界".repeat((MAX_ATTACHMENT_TEXT_BYTES / 6) + 16);
    let trunc_att: LlmMediaAttachment =
        build_attachment_from_bytes("notes.txt", "text/plain", long_utf8_text.as_bytes(), None)
            .unwrap();
    assert!(trunc_att.get_text_extract().contains("showing first"));
    let big_mp4_path: PathBuf = ws.join("huge_disk_video.mp4");
    {
        let f: fs::File = fs::File::create(&big_mp4_path).unwrap();
        f.set_len((MAX_ATTACHMENT_BINARY_INLINE_BYTES as u64) + 64)
            .unwrap();
    }
    let big_mp4_att: LlmMediaAttachment = read_attachment_from_path(&big_mp4_path).unwrap();
    assert!(big_mp4_att.is_video());
    assert!(big_mp4_att.get_base64_data().is_empty());
    assert!(
        big_mp4_att
            .get_text_extract()
            .contains("huge_disk_video.mp4")
    );
    let win_uri_paths: Vec<PathBuf> =
        parse_clipboard_file_uri_list("file:///C:/Users/alice/bad%ZZ.mp4\n");
    assert_eq!(
        win_uri_paths,
        vec![PathBuf::from("C:/Users/alice/bad%ZZ.mp4")]
    );
    let big_inline_vid: Vec<u8> = vec![0x00u8; (1024 * 1024) + 64];
    let _: LlmMediaAttachment = state
        .attach_file_from_bytes("   ", "video/mp4", &big_inline_vid)
        .unwrap();
    state.submit_user_input("check mb chip");
    let mb_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let has_mb_chip: bool = mb_msgs.iter().any(|m: &ChatMessageData| {
        m.get_attachments()
            .iter()
            .any(|a: &ChatAttachment| a.get_size_label().contains("MB"))
    });
    assert!(has_mb_chip);
    let _: bool = state.try_paste_clipboard_media();
    let reg: SharedPluginRegistry = Arc::clone(&state.plugin_registry);
    let cu_zoom: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_ZOOM.to_string(),
        r#"{"x":0,"y":0,"width":20,"height":20,"frame_width":200,"frame_height":200,"scale":2}"#
            .to_string(),
    );
    let cu_out: PluginToolCallResult = dispatch_registry_tool_call(&reg, &cu_zoom).unwrap();
    assert!(cu_out.get_ok());
    let unknown_req: PluginToolCallRequest =
        PluginToolCallRequest::new("nonexistent_plugin_tool".to_string(), "{}".to_string());
    assert!(dispatch_registry_tool_call(&reg, &unknown_req).is_none());
    let analytics_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_ANALYTICS_SUMMARY.to_string(),
        r#"{"granularity":"day"}"#.to_string(),
    );
    assert!(dispatch_registry_tool_call(&reg, &analytics_req).is_some());
    {
        let mut guard: RwLockWriteGuard<'_, PluginRegistry> = reg.blocking_write();
        guard
            .disable_plugin(PLUGIN_ID_BUILTIN_COMPUTER_USE)
            .unwrap();
    }
    assert!(dispatch_registry_tool_call(&reg, &cu_zoom).is_none());
    assert_eq!(collapse_single_line_summary("   \n\t ", 8), "");
    assert_eq!(collapse_single_line_summary("abc", 0), "…");
    assert_eq!(
        LlmMediaAttachment::new(
            "text/plain".to_string(),
            "note.txt".to_string(),
            String::new(),
            "hello".to_string()
        )
        .media_badge_label(),
        "FILE"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_clipboard_reader_extracts_filenames_file_url_png_jpeg_and_tiff_from_unique_pasteboard() {
    #[link(name = "AppKit", kind = "framework")]
    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }
    unsafe {
        assert_eq!(
            read_macos_clipboard_media_from_pb(null_mut()),
            NativeClipboardMedia::None
        );
        let cls_pb: *mut c_void = objc_getClass(c"NSPasteboard".as_ptr());
        let cls_str: *mut c_void = objc_getClass(c"NSString".as_ptr());
        let cls_arr: *mut c_void = objc_getClass(c"NSArray".as_ptr());
        let cls_data: *mut c_void = objc_getClass(c"NSData".as_ptr());
        let cls_bmp: *mut c_void = objc_getClass(c"NSBitmapImageRep".as_ptr());
        let sel_unique: *mut c_void = sel_registerName(c"pasteboardWithUniqueName".as_ptr());
        let sel_clear: *mut c_void = sel_registerName(c"clearContents".as_ptr());
        let sel_release: *mut c_void = sel_registerName(c"releaseGlobally".as_ptr());
        let sel_str: *mut c_void = sel_registerName(c"stringWithUTF8String:".as_ptr());
        let sel_arr_obj: *mut c_void = sel_registerName(c"arrayWithObject:".as_ptr());
        let sel_data_bytes: *mut c_void = sel_registerName(c"dataWithBytes:length:".as_ptr());
        let sel_set_plist: *mut c_void = sel_registerName(c"setPropertyList:forType:".as_ptr());
        let sel_set_data: *mut c_void = sel_registerName(c"setData:forType:".as_ptr());
        let sel_alloc: *mut c_void = sel_registerName(c"alloc".as_ptr());
        let sel_init_bmp: *mut c_void = sel_registerName(
            c"initWithBitmapDataPlanes:pixelsWide:pixelsHigh:bitsPerSample:samplesPerPixel:hasAlpha:isPlanar:colorSpaceName:bytesPerRow:bitsPerPixel:"
                .as_ptr(),
        );
        let sel_tiff_repr: *mut c_void = sel_registerName(c"TIFFRepresentation".as_ptr());
        let msg0: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        let msg0_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            transmute(objc_msgSend as *const c_void);
        let msg0_isize: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
            transmute(objc_msgSend as *const c_void);
        let msg1_cstr: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_char,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let msg1_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        let msg2_bytes: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const u8,
            usize,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let msg2_bool: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> bool = transmute(objc_msgSend as *const c_void);
        let msg_init_bmp: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut *mut u8,
            isize,
            isize,
            isize,
            isize,
            bool,
            bool,
            *mut c_void,
            isize,
            isize,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let pb: *mut c_void = msg0(cls_pb, sel_unique);
        assert!(!pb.is_null());
        let _: isize = msg0_isize(pb, sel_clear);
        assert_eq!(
            read_macos_clipboard_media_from_pb(pb),
            NativeClipboardMedia::None
        );
        let path_ns: *mut c_void = msg1_cstr(cls_str, sel_str, c"/tmp/finder_drop.mp4".as_ptr());
        let arr_ns: *mut c_void = msg1_obj(cls_arr, sel_arr_obj, path_ns);
        let type_fn: *mut c_void = msg1_cstr(cls_str, sel_str, c"NSFilenamesPboardType".as_ptr());
        let _: bool = msg2_bool(pb, sel_set_plist, arr_ns, type_fn);
        assert_eq!(
            read_macos_clipboard_media_from_pb(pb),
            NativeClipboardMedia::Files(vec![PathBuf::from("/tmp/finder_drop.mp4")])
        );
        let _: isize = msg0_isize(pb, sel_clear);
        let uri_bytes: &[u8] = b"file:///tmp/copied%20clip.mov";
        let uri_data: *mut c_void = msg2_bytes(
            cls_data,
            sel_data_bytes,
            uri_bytes.as_ptr(),
            uri_bytes.len(),
        );
        let type_uri: *mut c_void = msg1_cstr(cls_str, sel_str, c"public.file-url".as_ptr());
        let _: bool = msg2_bool(pb, sel_set_data, uri_data, type_uri);
        assert_eq!(
            read_macos_clipboard_media_from_pb(pb),
            NativeClipboardMedia::Files(vec![PathBuf::from("/tmp/copied clip.mov")])
        );
        let _: isize = msg0_isize(pb, sel_clear);
        let png_raw: [u8; 4] = [0x89, b'P', b'N', b'G'];
        let png_ns: *mut c_void =
            msg2_bytes(cls_data, sel_data_bytes, png_raw.as_ptr(), png_raw.len());
        let type_png: *mut c_void = msg1_cstr(cls_str, sel_str, c"public.png".as_ptr());
        let _: bool = msg2_bool(pb, sel_set_data, png_ns, type_png);
        assert_eq!(
            read_macos_clipboard_media_from_pb(pb),
            NativeClipboardMedia::Binary {
                filename: "pasted-image.png".to_string(),
                mime_type: "image/png".to_string(),
                bytes: png_raw.to_vec(),
            }
        );
        let _: isize = msg0_isize(pb, sel_clear);
        let jpg_raw: [u8; 3] = [0xFF, 0xD8, 0xFF];
        let jpg_ns: *mut c_void =
            msg2_bytes(cls_data, sel_data_bytes, jpg_raw.as_ptr(), jpg_raw.len());
        let type_jpg: *mut c_void = msg1_cstr(cls_str, sel_str, c"public.jpeg".as_ptr());
        let _: bool = msg2_bool(pb, sel_set_data, jpg_ns, type_jpg);
        assert_eq!(
            read_macos_clipboard_media_from_pb(pb),
            NativeClipboardMedia::Binary {
                filename: "pasted-image.jpg".to_string(),
                mime_type: "image/jpeg".to_string(),
                bytes: jpg_raw.to_vec(),
            }
        );
        let _: isize = msg0_isize(pb, sel_clear);
        let cs_ns: *mut c_void = msg1_cstr(cls_str, sel_str, c"NSCalibratedRGBColorSpace".as_ptr());
        let bmp_alloc: *mut c_void = msg0(cls_bmp, sel_alloc);
        let bmp: *mut c_void = msg_init_bmp(
            bmp_alloc,
            sel_init_bmp,
            null_mut(),
            1,
            1,
            8,
            4,
            true,
            false,
            cs_ns,
            4,
            32,
        );
        let tiff_ns: *mut c_void = msg0(bmp, sel_tiff_repr);
        let type_tiff: *mut c_void = msg1_cstr(cls_str, sel_str, c"public.tiff".as_ptr());
        let _: bool = msg2_bool(pb, sel_set_data, tiff_ns, type_tiff);
        match read_macos_clipboard_media_from_pb(pb) {
            NativeClipboardMedia::Binary {
                filename,
                mime_type,
                bytes,
            } => {
                assert_eq!(filename, "pasted-image.png");
                assert_eq!(mime_type, "image/png");
                assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
            }
            other => panic!("expected TIFF converted to PNG binary, got {other:?}"),
        }
        msg0_void(pb, sel_release);
    }
}

#[cfg(unix)]
#[test]
fn linux_clipboard_reader_exercises_wl_paste_and_xclip_fallback() {
    let dir: PathBuf = make_app_temp_dir("linux-clip-bins");
    let wl_uri: PathBuf = dir.join("wl_uri.sh");
    let wl_txt: PathBuf = dir.join("wl_txt.sh");
    let xclip_png: PathBuf = dir.join("xclip_png.sh");
    let missing: PathBuf = dir.join("nonexistent-clipboard-bin");
    fs::write(
        &wl_uri,
        "#!/bin/sh\nif [ \"$1\" = \"--list-types\" ]; then printf 'text/uri-list\\ntext/plain\\n'; else printf 'file:///tmp/way%%20clip.mp4\\n'; fi\n",
    )
    .unwrap();
    fs::write(
        &wl_txt,
        "#!/bin/sh\nif [ \"$1\" = \"--list-types\" ]; then printf 'text/plain\\n'; fi\n",
    )
    .unwrap();
    fs::write(
        &xclip_png,
        "#!/bin/sh\nfor a in \"$@\"; do if [ \"$a\" = \"TARGETS\" ]; then printf 'image/png\\n'; exit 0; fi; done\nprintf '\\211PNG'\n",
    )
    .unwrap();
    for script in [&wl_uri, &wl_txt, &xclip_png] {
        let mut perms: fs::Permissions = fs::metadata(script).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(script, perms).unwrap();
    }
    let wl_uri_s: String = wl_uri.to_string_lossy().into_owned();
    let wl_txt_s: String = wl_txt.to_string_lossy().into_owned();
    let xclip_png_s: String = xclip_png.to_string_lossy().into_owned();
    let missing_s: String = missing.to_string_lossy().into_owned();

    assert_eq!(
        read_linux_clipboard_media_with_bins(&wl_uri_s, &xclip_png_s),
        NativeClipboardMedia::Files(vec![PathBuf::from("/tmp/way clip.mp4")])
    );
    assert_eq!(
        read_linux_clipboard_media_with_bins(&wl_txt_s, &xclip_png_s),
        NativeClipboardMedia::None
    );
    assert_eq!(
        read_linux_clipboard_media_with_bins(&missing_s, &xclip_png_s),
        NativeClipboardMedia::Binary {
            filename: "pasted-image.png".to_string(),
            mime_type: "image/png".to_string(),
            bytes: vec![0x89, b'P', b'N', b'G'],
        }
    );
    assert_eq!(
        read_linux_clipboard_media_with_bins(&missing_s, &missing_s),
        NativeClipboardMedia::None
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
