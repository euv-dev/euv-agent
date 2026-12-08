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
    let b64: String = encode_base64_standard(&jpeg_bytes);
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
    let roundtrip: Vec<u8> =
        decode_base64_standard(att.get_base64_data()).expect("base64 should roundtrip");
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
    let cached_cam: LiveVisionFrame = build_live_vision_frame_from_encoded(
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
    match capture_live_screen_frame() {
        Ok(frame) => {
            assert_eq!(frame.get_source(), VisionCaptureSource::Screen);
            assert!(frame.get_width() > 0);
            assert!(frame.get_height() > 0);
            assert!(!frame.get_encoded_bytes().is_empty());
            assert!(frame.has_rgba_preview());
            assert!(frame.get_preview_width() <= VISION_PREVIEW_MAX_EDGE_PX);
            assert!(frame.get_preview_height() <= VISION_PREVIEW_MAX_EDGE_PX);
            let att: LlmMediaAttachment = frame.to_llm_media_attachment();
            assert!(att.is_image());
            assert!(att.data_uri().starts_with("data:image/jpeg;base64,"));
        }
        Err(err_msg) => {
            assert_eq!(err_msg, ERR_VISION_SCREEN_CAPTURE_FAILED);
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
        execute_agent_tool_call(&engine, &flip_call);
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
        execute_agent_tool_call(&engine, &denied_call);
    assert!(denied_json.contains("\"consent_required\":true"));

    engine.set_camera_enabled(true);
    let cached: LiveVisionFrame = build_live_vision_frame_from_encoded(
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
