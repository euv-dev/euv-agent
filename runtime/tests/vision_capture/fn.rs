use super::*;

fn build_test_bmp_24(width: u32, height: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
    let row_unpadded: usize = (width as usize) * 3;
    let row_stride: usize = (row_unpadded + 3) & !3;
    let pixel_bytes: usize = row_stride * (height as usize);
    let file_size: u32 = (54 + pixel_bytes) as u32;
    let mut out: Vec<u8> = vec![0; 54 + pixel_bytes];
    out[0] = b'B';
    out[1] = b'M';
    out[2..6].copy_from_slice(&file_size.to_le_bytes());
    out[10..14].copy_from_slice(&54u32.to_le_bytes());
    out[14..18].copy_from_slice(&40u32.to_le_bytes());
    out[18..22].copy_from_slice(&(width as i32).to_le_bytes());
    out[22..26].copy_from_slice(&(height as i32).to_le_bytes());
    out[26..28].copy_from_slice(&1u16.to_le_bytes());
    out[28..30].copy_from_slice(&24u16.to_le_bytes());
    for y in 0..(height as usize) {
        for x in 0..(width as usize) {
            let off: usize = 54 + y * row_stride + x * 3;
            out[off] = b;
            out[off + 1] = g;
            out[off + 2] = r;
        }
    }
    out
}

fn build_test_ppm_p6(width: u32, height: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
    let mut out: Vec<u8> = format!("P6\n{width} {height}\n255\n").into_bytes();
    for _ in 0..(width * height) {
        out.push(r);
        out.push(g);
        out.push(b);
    }
    out
}

fn build_minimal_jpeg_sof0(width: u16, height: u16) -> Vec<u8> {
    let h_bytes: [u8; 2] = height.to_be_bytes();
    let w_bytes: [u8; 2] = width.to_be_bytes();
    vec![
        0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08, h_bytes[0], h_bytes[1], w_bytes[0], w_bytes[1],
        0x01, 0x01, 0x11, 0x00, 0xFF, 0xD9,
    ]
}

#[test]
fn camera_facing_flip_labels_and_loose_parsing() {
    assert_eq!(CameraFacing::Front.flip(), CameraFacing::Back);
    assert_eq!(CameraFacing::Back.flip(), CameraFacing::Front);
    assert_eq!(CameraFacing::Front.as_str(), "front");
    assert_eq!(CameraFacing::Back.as_str(), "back");
    assert_eq!(CameraFacing::Front.display_label(), "Front");
    assert_eq!(CameraFacing::Back.display_label(), "Back");
    assert_eq!(
        CameraFacing::parse_loose("front"),
        Some(CameraFacing::Front)
    );
    assert_eq!(
        CameraFacing::parse_loose("selfie"),
        Some(CameraFacing::Front)
    );
    assert_eq!(CameraFacing::parse_loose("BACK"), Some(CameraFacing::Back));
    assert_eq!(CameraFacing::parse_loose("rear"), Some(CameraFacing::Back));
    assert_eq!(
        CameraFacing::parse_loose("environment"),
        Some(CameraFacing::Back)
    );
    assert_eq!(CameraFacing::parse_loose("unknown-xyz"), None);
    assert_eq!(VisionCaptureSource::Camera.as_str(), "camera");
    assert_eq!(VisionCaptureSource::Screen.as_str(), "screen");
    assert_eq!(VisionCaptureSource::Camera.display_label(), "Camera");
    assert_eq!(VisionCaptureSource::Screen.display_label(), "Screen Share");
    assert_eq!(
        VisionCaptureSource::parse_loose("screen"),
        Some(VisionCaptureSource::Screen)
    );
    assert_eq!(
        VisionCaptureSource::parse_loose("camera"),
        Some(VisionCaptureSource::Camera)
    );
}

#[test]
fn camera_enumeration_parsers_and_facing_selection() {
    let sp_json: &str = r#"{
        "SPCameraDataType": [
            { "_name": "FaceTime HD Camera", "spcamera_unique-id": "uid-front-1" },
            { "_name": "iPhone Continuity Desk View Camera", "spcamera_unique-id": "uid-back-2" }
        ]
    }"#;
    let sp_devs: Vec<CameraDeviceDescriptor> = parse_macos_system_profiler_cameras_json(sp_json);
    assert_eq!(sp_devs.len(), 2);
    assert_eq!(sp_devs[0].get_facing(), CameraFacing::Front);
    assert_eq!(sp_devs[1].get_facing(), CameraFacing::Back);

    let avf_stderr: &str = concat!(
        "[AVFoundation indev @ 0x1] AVFoundation video devices:\n",
        "[AVFoundation indev @ 0x1] [0] FaceTime HD Camera\n",
        "[AVFoundation indev @ 0x1] [1] External USB Rear Camera\n",
        "[AVFoundation indev @ 0x1] [2] Capture screen 0\n",
        "[AVFoundation indev @ 0x1] AVFoundation audio devices:\n",
        "[AVFoundation indev @ 0x1] [0] MacBook Pro Microphone\n"
    );
    let avf_devs: Vec<CameraDeviceDescriptor> = parse_ffmpeg_avfoundation_video_devices(avf_stderr);
    assert_eq!(avf_devs.len(), 2);
    assert_eq!(avf_devs[0].get_id(), "0");
    assert_eq!(avf_devs[0].get_facing(), CameraFacing::Front);
    assert_eq!(avf_devs[1].get_id(), "1");
    assert_eq!(avf_devs[1].get_facing(), CameraFacing::Back);

    let selected_back: Option<CameraDeviceDescriptor> =
        select_camera_for_facing(&avf_devs, CameraFacing::Back);
    assert_eq!(
        selected_back
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        Some("1")
    );
    let selected_front: Option<CameraDeviceDescriptor> =
        select_camera_for_facing(&avf_devs, CameraFacing::Front);
    assert_eq!(
        selected_front
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        Some("0")
    );

    let single_only: Vec<CameraDeviceDescriptor> = vec![avf_devs[0].clone()];
    let fallback_back: Option<CameraDeviceDescriptor> =
        select_camera_for_facing(&single_only, CameraFacing::Back);
    assert_eq!(
        fallback_back
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        Some("0")
    );

    let dshow_stderr: &str = concat!(
        "[dshow @ 0x1] DirectShow video devices\n",
        "[dshow @ 0x1]  \"Integrated Webcam\"\n",
        "[dshow @ 0x1]     Alternative name \"@device_pnp_front\"\n",
        "[dshow @ 0x1]  \"Rear World Camera\"\n",
        "[dshow @ 0x1] DirectShow audio devices\n",
        "[dshow @ 0x1]  \"Microphone\"\n"
    );
    let dshow_devs: Vec<CameraDeviceDescriptor> = parse_ffmpeg_dshow_video_devices(dshow_stderr);
    assert_eq!(dshow_devs.len(), 2);
    assert_eq!(dshow_devs[0].get_facing(), CameraFacing::Front);
    assert_eq!(dshow_devs[1].get_facing(), CameraFacing::Back);
}

#[test]
fn vision_frame_decode_downscale_base64_and_llm_attachment() {
    let bmp: Vec<u8> = build_test_bmp_24(320, 160, 42, 128, 210);
    let decoded_bmp: (u32, u32, Vec<u8>) = decode_bmp_rgba(&bmp).expect("bmp should decode");
    assert_eq!(decoded_bmp.0, 320);
    assert_eq!(decoded_bmp.1, 160);
    assert_eq!(decoded_bmp.2[0], 42);
    assert_eq!(decoded_bmp.2[1], 128);
    assert_eq!(decoded_bmp.2[2], 210);
    assert_eq!(decoded_bmp.2[3], 255);

    let (tw, th, thumb): (u32, u32, Vec<u8>) =
        downscale_rgba_thumbnail(&decoded_bmp.2, decoded_bmp.0, decoded_bmp.1, 240);
    assert_eq!(tw, 240);
    assert_eq!(th, 120);
    assert_eq!(thumb.len(), (240 * 120 * 4) as usize);
    assert_eq!(thumb[0], 42);
    assert_eq!(thumb[1], 128);
    assert_eq!(thumb[2], 210);
    assert_eq!(thumb[3], 255);

    let ppm: Vec<u8> = build_test_ppm_p6(8, 4, 200, 50, 25);
    let decoded_ppm: (u32, u32, Vec<u8>) = decode_ppm_rgba(&ppm).expect("ppm should decode");
    assert_eq!(decoded_ppm.0, 8);
    assert_eq!(decoded_ppm.1, 4);
    assert_eq!(decoded_ppm.2[0], 200);
    assert_eq!(decoded_ppm.2[1], 50);
    assert_eq!(decoded_ppm.2[2], 25);

    let jpeg_bytes: Vec<u8> = build_minimal_jpeg_sof0(640, 480);
    let b64: String = OmniMemoryStore::encode_base64_standard(&jpeg_bytes);
    let data_uri_input: String = format!("data:image/jpeg;base64,{b64}");
    let frame: LiveVisionFrame = build_live_vision_frame_from_base64(
        VisionCaptureSource::Camera,
        Some(CameraFacing::Back),
        VISION_MIME_JPEG,
        &data_uri_input,
        Some(decoded_bmp),
        1_700_000_000,
    )
    .expect("base64 jpeg frame should build");
    assert_eq!(frame.get_width(), 640);
    assert_eq!(frame.get_height(), 480);
    assert_eq!(frame.try_get_facing(), Some(CameraFacing::Back));
    assert!(frame.has_rgba_preview());
    assert_eq!(frame.get_preview_width(), 240);
    assert_eq!(frame.get_preview_height(), 120);

    let att: LlmMediaAttachment = frame.to_llm_media_attachment();
    assert!(att.is_image());
    assert_eq!(att.get_mime_type(), VISION_MIME_JPEG);
    assert_eq!(att.get_filename(), "live-camera-back.jpg");
    assert!(att.data_uri().starts_with("data:image/jpeg;base64,"));
    let roundtrip: Vec<u8> = LiveVisionFrame::decode_base64_standard(att.get_base64_data())
        .expect("base64 should roundtrip");
    assert_eq!(roundtrip, jpeg_bytes);
}

#[test]
fn vision_consent_guard_and_ai_tool_dispatch() {
    let schemas: Vec<Value> = build_vision_tool_schemas();
    assert_eq!(schemas.len(), 3);
    assert!(is_vision_tool_name(TOOL_CAPTURE_CAMERA_FRAME));
    assert!(is_vision_tool_name(TOOL_FLIP_CAMERA));
    assert!(is_vision_tool_name(TOOL_CAPTURE_SCREEN_FRAME));
    assert!(!is_vision_tool_name("read_file"));

    let mut perms: VisionSessionPermissions = VisionSessionPermissions::default();
    assert!(!perms.get_camera_enabled());
    assert!(!perms.get_screen_share_enabled());
    assert_eq!(perms.get_camera_facing(), CameraFacing::Front);

    let denied_cam: VisionToolExecutionOutcome = execute_vision_tool_with_permissions(
        TOOL_CAPTURE_CAMERA_FRAME,
        &Value::Object(Map::new()),
        &mut perms,
        None,
        None,
    );
    assert!(denied_cam.try_get_attachment().is_none());
    assert!(denied_cam.get_json_output().contains("consent_required"));
    assert!(denied_cam.get_json_output().contains("Camera access"));

    let denied_scr: VisionToolExecutionOutcome = execute_vision_tool_with_permissions(
        TOOL_CAPTURE_SCREEN_FRAME,
        &Value::Object(Map::new()),
        &mut perms,
        None,
        None,
    );
    assert!(denied_scr.try_get_attachment().is_none());
    assert!(denied_scr.get_json_output().contains("consent_required"));
    assert!(denied_scr.get_json_output().contains("Screen sharing"));

    let flip_out: VisionToolExecutionOutcome = execute_vision_tool_with_permissions(
        TOOL_FLIP_CAMERA,
        &Value::Object(Map::new()),
        &mut perms,
        None,
        None,
    );
    assert_eq!(perms.get_camera_facing(), CameraFacing::Back);
    assert_eq!(flip_out.try_get_updated_facing(), Some(CameraFacing::Back));
    assert!(
        flip_out
            .get_json_output()
            .contains("\"active_facing\":\"back\"")
    );

    let mut explicit_front_map: Map<String, Value> = Map::new();
    let _: Option<Value> =
        explicit_front_map.insert("facing".to_string(), Value::String("front".to_string()));
    let flip_front: VisionToolExecutionOutcome = execute_vision_tool_with_permissions(
        TOOL_FLIP_CAMERA,
        &Value::Object(explicit_front_map),
        &mut perms,
        None,
        None,
    );
    assert_eq!(perms.get_camera_facing(), CameraFacing::Front);
    assert_eq!(
        flip_front.try_get_updated_facing(),
        Some(CameraFacing::Front)
    );

    let _: &mut VisionSessionPermissions = perms.set_camera_enabled(true);
    let cached_cam: LiveVisionFrame = LiveVisionFrame::build_from_encoded(
        VisionCaptureSource::Camera,
        Some(CameraFacing::Front),
        VISION_MIME_JPEG,
        build_minimal_jpeg_sof0(320, 240),
        None,
        1_700_000_001,
    )
    .expect("cached camera frame should build");
    let cam_out: VisionToolExecutionOutcome = execute_vision_tool_with_permissions(
        TOOL_CAPTURE_CAMERA_FRAME,
        &Value::Object(Map::new()),
        &mut perms,
        Some(&cached_cam),
        None,
    );
    assert!(cam_out.try_get_attachment().is_some());
    assert!(
        cam_out
            .try_get_attachment()
            .as_ref()
            .map(LlmMediaAttachment::is_image)
            .unwrap_or(false)
    );
    assert!(
        cam_out
            .get_json_output()
            .contains("\"attached_for_vision\":true")
    );
}

#[cfg(target_os = "macos")]
#[test]
fn macos_native_screen_capture_smoke() {
    match LiveVisionFrame::capture_screen_frame() {
        Ok(frame) => {
            assert_eq!(frame.get_source(), VisionCaptureSource::Screen);
            assert!(frame.get_width() > 0);
            assert!(frame.get_height() > 0);
            assert!(frame.get_width() <= VISION_CAPTURE_MAX_DIMENSION_PX);
            assert!(frame.get_height() <= VISION_CAPTURE_MAX_DIMENSION_PX);
            assert!(!frame.get_encoded_bytes().is_empty());
            assert!(frame.get_encoded_bytes().len() <= VISION_TARGET_MAX_LLM_BYTES);
            assert!(frame.has_rgba_preview());
            assert!(frame.get_preview_width() <= VISION_PREVIEW_MAX_EDGE_PX);
            assert!(frame.get_preview_height() <= VISION_PREVIEW_MAX_EDGE_PX);
            let att: LlmMediaAttachment = frame.to_llm_media_attachment();
            assert!(att.is_image());
            assert!(att.data_uri().starts_with("data:image/jpeg;base64,"));
        }
        Err(err_msg) => {
            assert!(
                err_msg.contains("Screen Recording") || err_msg == ERR_VISION_SCREEN_CAPTURE_FAILED
            );
        }
    }
}

#[test]
fn runtime_engine_and_llm_tool_schemas_wire_vision_tools_with_consent() {
    let dir: PathBuf = make_temp_dir("vision-engine-wire");
    let engine: AgentRuntimeEngine =
        AgentRuntimeEngine::create(dir, None, DevicePlatform::MacOs, PermissionMode::AutoSafe);
    let schemas: Vec<Value> = build_agent_tool_schemas();
    let names: Vec<String> = schemas
        .iter()
        .filter_map(|s: &Value| {
            s.pointer("/function/name")
                .and_then(|v: &Value| v.as_str())
                .map(str::to_string)
        })
        .collect();
    assert!(names.contains(&TOOL_CAPTURE_CAMERA_FRAME.to_string()));
    assert!(names.contains(&TOOL_FLIP_CAMERA.to_string()));
    assert!(names.contains(&TOOL_CAPTURE_SCREEN_FRAME.to_string()));

    let flip_call: LlmToolCall = LlmToolCall::new(
        "tc-flip-1".to_string(),
        TOOL_FLIP_CAMERA.to_string(),
        "{}".to_string(),
    );
    let (flip_json, mutated, approval): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &flip_call);
    assert!(!mutated);
    assert!(approval.is_none());
    assert!(flip_json.contains("\"active_facing\":\"back\""));
    assert_eq!(
        engine.vision_permissions().get_camera_facing(),
        CameraFacing::Back
    );

    let denied_call: LlmToolCall = LlmToolCall::new(
        "tc-cam-denied".to_string(),
        TOOL_CAPTURE_CAMERA_FRAME.to_string(),
        "{}".to_string(),
    );
    let (denied_json, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &denied_call);
    assert!(denied_json.contains("\"consent_required\":true"));

    engine.set_camera_enabled(true);
    let cached: LiveVisionFrame = LiveVisionFrame::build_from_encoded(
        VisionCaptureSource::Camera,
        Some(CameraFacing::Back),
        VISION_MIME_JPEG,
        build_minimal_jpeg_sof0(400, 300),
        None,
        1_700_000_002,
    )
    .expect("cached frame should build");
    engine.store_live_vision_frame(cached);
    let ok_outcome: VisionToolExecutionOutcome =
        engine.execute_vision_tool(TOOL_CAPTURE_CAMERA_FRAME, &Value::Object(Map::new()));
    assert!(ok_outcome.try_get_attachment().is_some());
    assert!(
        ok_outcome
            .get_json_output()
            .contains("\"attached_for_vision\":true")
    );

    engine.set_camera_enabled(false);
    assert!(
        engine
            .latest_vision_frame(VisionCaptureSource::Camera)
            .is_none()
    );
}

#[test]
fn single_camera_and_multi_camera_capture_plan_selects_distinct_lenses_or_mirrors() {
    let (empty_dev, empty_mirror, empty_hw): (Option<CameraDeviceDescriptor>, bool, bool) =
        resolve_camera_capture_plan(&[], CameraFacing::Front);
    assert!(empty_dev.is_none());
    assert!(empty_mirror);
    assert!(!empty_hw);
    assert!(ffmpeg_camera_scale_filter(true).contains("hflip"));
    assert!(!ffmpeg_camera_scale_filter(false).contains("hflip"));

    let single_devs: Vec<CameraDeviceDescriptor> = vec![CameraDeviceDescriptor::new(
        "0".to_string(),
        "FaceTime HD Camera".to_string(),
        CameraFacing::Front,
    )];
    let (single_front_dev, single_front_mirror, single_front_hw): (
        Option<CameraDeviceDescriptor>,
        bool,
        bool,
    ) = resolve_camera_capture_plan(&single_devs, CameraFacing::Front);
    assert_eq!(
        single_front_dev
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        Some("0")
    );
    assert!(single_front_mirror);
    assert!(!single_front_hw);

    let (single_back_dev, single_back_mirror, single_back_hw): (
        Option<CameraDeviceDescriptor>,
        bool,
        bool,
    ) = resolve_camera_capture_plan(&single_devs, CameraFacing::Back);
    assert_eq!(
        single_back_dev
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        Some("0")
    );
    assert!(!single_back_mirror);
    assert!(!single_back_hw);

    let dual_back_devs: Vec<CameraDeviceDescriptor> = vec![
        CameraDeviceDescriptor::new(
            "0".to_string(),
            "External Camera A".to_string(),
            CameraFacing::Back,
        ),
        CameraDeviceDescriptor::new(
            "1".to_string(),
            "External Camera B".to_string(),
            CameraFacing::Back,
        ),
    ];
    let (db_front, db_front_mirror, db_front_hw): (Option<CameraDeviceDescriptor>, bool, bool) =
        resolve_camera_capture_plan(&dual_back_devs, CameraFacing::Front);
    let (db_back, db_back_mirror, db_back_hw): (Option<CameraDeviceDescriptor>, bool, bool) =
        resolve_camera_capture_plan(&dual_back_devs, CameraFacing::Back);
    assert!(db_front_hw);
    assert!(db_back_hw);
    assert!(!db_front_mirror);
    assert!(!db_back_mirror);
    assert_ne!(
        db_front
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        db_back
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str())
    );

    let dual_front_devs: Vec<CameraDeviceDescriptor> = vec![
        CameraDeviceDescriptor::new(
            "0".to_string(),
            "FaceTime HD Camera".to_string(),
            CameraFacing::Front,
        ),
        CameraDeviceDescriptor::new(
            "1".to_string(),
            "USB Webcam".to_string(),
            CameraFacing::Front,
        ),
    ];
    let (df_front, _, df_front_hw): (Option<CameraDeviceDescriptor>, bool, bool) =
        resolve_camera_capture_plan(&dual_front_devs, CameraFacing::Front);
    let (df_back, _, df_back_hw): (Option<CameraDeviceDescriptor>, bool, bool) =
        resolve_camera_capture_plan(&dual_front_devs, CameraFacing::Back);
    assert!(df_front_hw);
    assert!(df_back_hw);
    assert_ne!(
        df_front
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str()),
        df_back
            .as_ref()
            .map(|d: &CameraDeviceDescriptor| d.get_id().as_str())
    );

    let rgba: Vec<u8> = vec![
        10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255,
    ];
    let flipped: Vec<u8> = flip_rgba_horizontal(&rgba, 2, 2);
    assert_eq!(
        flipped,
        vec![
            40, 50, 60, 255, 10, 20, 30, 255, 100, 110, 120, 255, 70, 80, 90, 255
        ]
    );
    assert!(flip_rgba_horizontal(&rgba, 0, 2).is_empty());
    assert!(flip_rgba_horizontal(&rgba[..8], 2, 2).is_empty());

    let mut frame: LiveVisionFrame = LiveVisionFrame::build_from_encoded(
        VisionCaptureSource::Camera,
        Some(CameraFacing::Front),
        VISION_MIME_JPEG,
        build_minimal_jpeg_sof0(640, 480),
        None,
        1_700_000_010,
    )
    .expect("camera frame should build");
    let _: &mut LiveVisionFrame = frame.set_mirrored(true).set_hardware_lens_switched(false);
    let meta: Value = frame.summary_metadata_json();
    assert_eq!(meta.get("mirrored").and_then(Value::as_bool), Some(true));
    assert_eq!(
        meta.get("flip_mode").and_then(Value::as_str),
        Some("single_camera_mirror")
    );
    let _: &mut LiveVisionFrame = frame.set_mirrored(false).set_hardware_lens_switched(true);
    let meta_hw: Value = frame.summary_metadata_json();
    assert_eq!(
        meta_hw.get("mirrored").and_then(Value::as_bool),
        Some(false)
    );
    assert_eq!(
        meta_hw.get("flip_mode").and_then(Value::as_str),
        Some("hardware_lens")
    );
}

#[test]
fn macos_screen_capture_error_surfaces_screen_recording_permission_guidance() {
    let denied_msg: String = format_macos_screen_capture_error(
        "screencapture: could not create image from display",
        true,
    );
    assert!(denied_msg.contains("Screen Recording"));
    assert!(denied_msg.contains("Privacy & Security"));
    let empty_msg: String = format_macos_screen_capture_error("", true);
    assert!(empty_msg.contains("Screen Recording"));
    let generic_msg: String = format_macos_screen_capture_error("unexpected display error", false);
    assert!(generic_msg.contains("unexpected display error"));
    assert!(!generic_msg.contains("Privacy & Security"));
    let budget: usize = VISION_TARGET_MAX_LLM_BYTES;
    assert!(budget <= 512 * 1024);

    #[cfg(target_os = "macos")]
    {
        let dir: PathBuf = make_temp_dir("vision-sips-compact");
        let jpg_path: PathBuf = dir.join("sample.jpg");
        let cap: Result<LiveVisionFrame, String> = LiveVisionFrame::capture_screen_frame();
        if let Ok(frame) = cap {
            fs::write(&jpg_path, frame.get_encoded_bytes()).expect("write temp screen jpg");
            compact_macos_jpeg_for_vision(&jpg_path, true, 1);
            let after_mirror: Vec<u8> = fs::read(&jpg_path).expect("read compacted jpg");
            assert!(!after_mirror.is_empty());
            compact_macos_jpeg_for_vision(&jpg_path, false, VISION_TARGET_MAX_LLM_BYTES);
            let after_std: Vec<u8> = fs::read(&jpg_path).expect("read std jpg");
            assert!(!after_std.is_empty());
        }
    }
}

#[test]
fn multimodal_screen_share_wire_payloads_preserve_images_across_all_four_providers() {
    let jpeg_bytes: Vec<u8> = build_minimal_jpeg_sof0(1280, 720);
    let raw_b64: String = OmniMemoryStore::encode_base64_standard(&jpeg_bytes);
    let prefixed_att: LlmMediaAttachment = LlmMediaAttachment::new(
        VISION_MIME_JPEG.to_string(),
        "live-screen.jpg".to_string(),
        format!("data:image/jpeg;base64,{raw_b64}"),
        String::new(),
    );
    let mut user_msg: LlmChatMessage = LlmChatMessage::new(
        LlmMessageRole::User,
        "What is currently displayed on my screen?".to_string(),
    );
    let _: &mut LlmChatMessage = user_msg.set_attachments(vec![prefixed_att.clone()]);
    let mut assistant_call: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    let _: &mut LlmChatMessage = assistant_call.set_tool_calls(vec![LlmToolCall::new(
        "call-scr-1".to_string(),
        TOOL_CAPTURE_SCREEN_FRAME.to_string(),
        "{}".to_string(),
    )]);
    let mut tool_msg: LlmChatMessage = LlmChatMessage::new(
        LlmMessageRole::Tool,
        r#"{"ok":true,"source":"screen","attached_for_vision":true}"#.to_string(),
    );
    let _: &mut LlmChatMessage = tool_msg
        .set_tool_call_id("call-scr-1".to_string())
        .set_tool_name(TOOL_CAPTURE_SCREEN_FRAME.to_string());
    let mut injected_user: LlmChatMessage = LlmChatMessage::new(
        LlmMessageRole::User,
        VISION_TOOL_INJECTED_USER_NOTE.to_string(),
    );
    let _: &mut LlmChatMessage = injected_user.set_attachments(vec![prefixed_att]);
    let convo: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "System".to_string()),
        user_msg,
        assistant_call,
        tool_msg,
        injected_user,
    ];
    let expected_uri: String = format!("data:image/jpeg;base64,{raw_b64}");

    let openai_chat: ModelProviderProfile = ModelProviderProfile::new(
        "custom-vlm".to_string(),
        "Custom Compatible".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "sk-test".to_string(),
        "custom-local-vlm".to_string(),
    );
    let (_, chat_payload): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&openai_chat, &convo, &[], false);
    let chat_msgs: &Vec<Value> = chat_payload["messages"]
        .as_array()
        .expect("openai chat messages array");
    assert_eq!(
        chat_msgs[1]["content"][1]["image_url"]["url"].as_str(),
        Some(expected_uri.as_str())
    );
    assert_eq!(
        chat_msgs[4]["content"][1]["image_url"]["url"].as_str(),
        Some(expected_uri.as_str())
    );

    let openai_resp: ModelProviderProfile = ModelProviderProfile::new(
        "resp-vlm".to_string(),
        "Responses".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let (_, resp_payload): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&openai_resp, &convo, &[], false);
    let resp_input: &Vec<Value> = resp_payload["input"]
        .as_array()
        .expect("openai responses input array");
    assert_eq!(
        resp_input[0]["content"][1]["type"].as_str(),
        Some("input_image")
    );
    assert_eq!(
        resp_input[0]["content"][1]["image_url"].as_str(),
        Some(expected_uri.as_str())
    );
    assert_eq!(
        resp_input[3]["content"][1]["image_url"].as_str(),
        Some(expected_uri.as_str())
    );

    let anthropic: ModelProviderProfile = ModelProviderProfile::new(
        "claude-vlm".to_string(),
        "Anthropic".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant-test".to_string(),
        "claude-sonnet-4".to_string(),
    );
    let (_, anth_payload): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&anthropic, &convo, &[], false);
    let anth_msgs: &Vec<Value> = anth_payload["messages"]
        .as_array()
        .expect("anthropic messages array");
    assert_eq!(
        anth_msgs[0]["content"][0]["source"]["data"].as_str(),
        Some(raw_b64.as_str())
    );
    assert_eq!(
        anth_msgs[2]["content"][1]["source"]["data"].as_str(),
        Some(raw_b64.as_str())
    );

    let gemini: ModelProviderProfile = ModelProviderProfile::new(
        "gemini-vlm".to_string(),
        "Gemini".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com/v1beta".to_string(),
        "ai-test".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (_, gem_payload): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&gemini, &convo, &[], false);
    let gem_contents: &Vec<Value> = gem_payload["contents"]
        .as_array()
        .expect("gemini contents array");
    assert_eq!(
        gem_contents[0]["parts"][1]["inlineData"]["data"].as_str(),
        Some(raw_b64.as_str())
    );
    assert_eq!(
        gem_contents[2]["parts"][2]["inlineData"]["data"].as_str(),
        Some(raw_b64.as_str())
    );
}

#[test]
fn active_screen_share_injects_system_context_and_attaches_frame_on_user_turn() {
    let dir: PathBuf = make_temp_dir("vision-screen-convo");
    let engine: AgentRuntimeEngine =
        AgentRuntimeEngine::create(dir, None, DevicePlatform::MacOs, PermissionMode::AutoSafe);
    let off_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert!(
        !off_sys[0]
            .get_content()
            .contains("Live Screen Share is ACTIVE")
    );
    assert!(
        !off_sys[1]
            .get_content()
            .contains("Live Screen Share is ACTIVE")
    );

    engine.set_screen_share_enabled(true);
    let on_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert_eq!(on_sys[0].get_content(), off_sys[0].get_content());
    assert!(
        on_sys[1]
            .get_content()
            .contains("Live Screen Share is ACTIVE")
    );
    assert!(on_sys[1].get_content().contains(TOOL_CAPTURE_SCREEN_FRAME));

    let cached_screen: LiveVisionFrame = LiveVisionFrame::build_from_encoded(
        VisionCaptureSource::Screen,
        None,
        VISION_MIME_JPEG,
        build_minimal_jpeg_sof0(1280, 720),
        None,
        AgentRuntimeEngine::current_epoch_secs(),
    )
    .expect("cached screen frame should build");
    engine.store_live_vision_frame(cached_screen);

    let mut convo: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "sys".to_string()),
        LlmChatMessage::new(
            LlmMessageRole::User,
            "Read the error message shown on my screen.".to_string(),
        ),
    ];
    let added: usize =
        ProviderStepResponse::attach_active_live_vision_frames_to_convo(&engine, &mut convo, false);
    assert_eq!(added, 1);
    assert_eq!(convo[1].get_attachments().len(), 1);
    assert!(convo[1].get_attachments()[0].is_image());
    assert_eq!(
        convo[1].get_attachments()[0].get_filename(),
        "live-screen.jpg"
    );
    assert!(convo[1].get_content().contains(LIVE_SCREEN_SHARE_USER_HINT));

    let added_again: usize =
        ProviderStepResponse::attach_active_live_vision_frames_to_convo(&engine, &mut convo, false);
    assert_eq!(added_again, 0);
    assert_eq!(convo[1].get_attachments().len(), 1);

    let mut no_user_convo: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::System,
        "sys".to_string(),
    )];
    assert_eq!(
        ProviderStepResponse::attach_active_live_vision_frames_to_convo(
            &engine,
            &mut no_user_convo,
            false
        ),
        0
    );

    engine.set_camera_enabled(true);
    let cam_front_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert_eq!(cam_front_sys[0].get_content(), off_sys[0].get_content());
    assert!(cam_front_sys[1].get_content().contains("facing: front"));
    let _: CameraFacing = engine.flip_camera_facing();
    let cam_back_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert_eq!(cam_back_sys[0].get_content(), off_sys[0].get_content());
    assert!(cam_back_sys[1].get_content().contains("facing: back"));

    let cached_cam: LiveVisionFrame = LiveVisionFrame::build_from_encoded(
        VisionCaptureSource::Camera,
        Some(CameraFacing::Back),
        VISION_MIME_JPEG,
        build_minimal_jpeg_sof0(640, 480),
        None,
        AgentRuntimeEngine::current_epoch_secs(),
    )
    .expect("cached back camera frame should build");
    engine.store_live_vision_frame(cached_cam);

    let mut empty_user_convo: Vec<LlmChatMessage> =
        vec![LlmChatMessage::new(LlmMessageRole::User, String::new())];
    let added_both: usize = ProviderStepResponse::attach_active_live_vision_frames_to_convo(
        &engine,
        &mut empty_user_convo,
        false,
    );
    assert_eq!(added_both, 2);
    assert!(
        empty_user_convo[0]
            .get_content()
            .contains(LIVE_SCREEN_SHARE_USER_HINT)
    );
    assert!(
        empty_user_convo[0]
            .get_content()
            .contains(LIVE_CAMERA_USER_HINT)
    );

    engine.set_camera_enabled(false);
    let stale_screen: LiveVisionFrame = LiveVisionFrame::build_from_encoded(
        VisionCaptureSource::Screen,
        None,
        VISION_MIME_JPEG,
        build_minimal_jpeg_sof0(640, 360),
        None,
        1,
    )
    .expect("stale screen frame should build");
    engine.store_live_vision_frame(stale_screen);
    let mut fresh_convo: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Check fresh screen.".to_string(),
    )];
    let added_fresh: usize = ProviderStepResponse::attach_active_live_vision_frames_to_convo(
        &engine,
        &mut fresh_convo,
        true,
    );
    assert_eq!(added_fresh, 1);
    assert_eq!(fresh_convo[0].get_attachments().len(), 1);

    engine.set_screen_share_enabled(false);
    let mut off_convo: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Vision off.".to_string(),
    )];
    assert_eq!(
        ProviderStepResponse::attach_active_live_vision_frames_to_convo(
            &engine,
            &mut off_convo,
            false
        ),
        0
    );
}

#[test]
fn vision_capture_crop_and_zoom_clamps_bounds_magnifies_pixels_and_maps_coordinates() {
    let mut rgba: Vec<u8> = Vec::with_capacity(4 * 4 * 4);
    for y in 0u8..4 {
        for x in 0u8..4 {
            rgba.push(x * 40);
            rgba.push(y * 50);
            rgba.push((x + y) * 20);
            rgba.push(255);
        }
    }
    assert!(
        LiveVisionFrame::crop_and_zoom_rgba(&rgba, 0, 4, VisionZoomRegion::new(0, 0, 1, 1), 2)
            .is_none()
    );
    assert!(
        LiveVisionFrame::crop_and_zoom_rgba(&rgba, 4, 0, VisionZoomRegion::new(0, 0, 1, 1), 2)
            .is_none()
    );
    assert!(
        LiveVisionFrame::crop_and_zoom_rgba(
            &rgba[..12],
            4,
            4,
            VisionZoomRegion::new(0, 0, 1, 1),
            2
        )
        .is_none()
    );
    let zoomed: VisionZoomResult =
        LiveVisionFrame::crop_and_zoom_rgba(&rgba, 4, 4, VisionZoomRegion::new(1, 2, 2, 1), 2)
            .expect("valid 2x zoom");
    assert_eq!(zoomed.get_output_width(), 4);
    assert_eq!(zoomed.get_output_height(), 2);
    assert_eq!(zoomed.get_source_x(), 1);
    assert_eq!(zoomed.get_source_y(), 2);
    assert_eq!(zoomed.get_source_width(), 2);
    assert_eq!(zoomed.get_source_height(), 1);
    assert_eq!(zoomed.get_scale(), 2);
    let bytes: &[u8] = zoomed.get_rgba_bytes();
    assert_eq!(bytes.len(), 4 * 2 * 4);
    assert_eq!(&bytes[0..4], &[40, 100, 60, 255]);
    assert_eq!(&bytes[4..8], &[40, 100, 60, 255]);
    assert_eq!(&bytes[8..12], &[80, 100, 80, 255]);
    assert_eq!(&bytes[16..20], &[40, 100, 60, 255]);
    assert_eq!(zoomed.map_point_to_source(0, 0), (1, 2));
    assert_eq!(zoomed.map_point_to_source(1, 1), (1, 2));
    assert_eq!(zoomed.map_point_to_source(3, 0), (2, 2));
    assert_eq!(zoomed.map_point_to_source(999, 999), (2, 2));
    let overflow: VisionZoomResult = LiveVisionFrame::crop_and_zoom_rgba(
        &rgba,
        4,
        4,
        VisionZoomRegion::new(u32::MAX, u32::MAX, u32::MAX, u32::MAX),
        99,
    )
    .expect("overflow region clamped");
    assert_eq!(overflow.get_source_x(), 3);
    assert_eq!(overflow.get_source_y(), 3);
    assert_eq!(overflow.get_source_width(), 1);
    assert_eq!(overflow.get_source_height(), 1);
    assert_eq!(overflow.get_scale(), VISION_ZOOM_MAX_SCALE);
    let full_extent: VisionZoomResult =
        LiveVisionFrame::crop_and_zoom_rgba(&rgba, 4, 4, VisionZoomRegion::new(2, 1, 0, 0), 0)
            .expect("zero extent clamps to remaining frame");
    assert_eq!(full_extent.get_source_width(), 2);
    assert_eq!(full_extent.get_source_height(), 3);
    assert_eq!(full_extent.get_scale(), VISION_ZOOM_MIN_SCALE);
    let wide_rgba: Vec<u8> = vec![7; 1200 * 4];
    let stepped: VisionZoomResult = LiveVisionFrame::crop_and_zoom_rgba(
        &wide_rgba,
        1200,
        1,
        VisionZoomRegion::new(0, 0, 1200, 1),
        4,
    )
    .expect("scale steps down to satisfy output edge cap");
    assert_eq!(stepped.get_scale(), 1);
    assert_eq!(stepped.get_output_width(), 1200);
    let mut frame: LiveVisionFrame = LiveVisionFrame::default();
    assert!(
        frame
            .crop_and_zoom(VisionZoomRegion::new(0, 0, 1, 1), 2)
            .is_none()
    );
    let _: &mut LiveVisionFrame = frame
        .set_rgba_preview(rgba)
        .set_preview_width(4)
        .set_preview_height(4);
    let frame_zoom: VisionZoomResult = frame
        .crop_and_zoom(VisionZoomRegion::new(1, 1, 1, 1), 2)
        .expect("frame preview zoom");
    assert_eq!(frame_zoom.get_output_width(), 2);
    assert_eq!(frame_zoom.get_output_height(), 2);
    let zero_scale: VisionZoomResult = VisionZoomResult::new(Vec::new(), 0, 0, 5, 6, 3, 2);
    assert_eq!(zero_scale.map_point_to_source(1, 1), (6, 7));
    assert_eq!(zero_scale.map_point_to_source(50, 50), (7, 7));
}
