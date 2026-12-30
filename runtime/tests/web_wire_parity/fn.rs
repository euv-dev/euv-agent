use super::*;

fn sample_profile(wire: ProviderWireApi, base_url: &str, model_id: &str) -> ModelProviderProfile {
    let mut profile: ModelProviderProfile = ModelProviderProfile::new(
        "web-test".to_string(),
        "Web Test Provider".to_string(),
        wire,
        base_url.to_string(),
        "sk-test-12345".to_string(),
        model_id.to_string(),
    );
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = headers.insert("X-Custom-Org".to_string(), "euv".to_string());
    let _: &mut ModelProviderProfile = profile.set_custom_headers(headers);
    profile
}

#[test]
fn build_provider_request_headers_covers_all_four_wire_protocols_and_custom_headers() {
    let openai_chat: ModelProviderProfile = sample_profile(
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1",
        "gpt-4o",
    );
    let chat_headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&openai_chat, "sk-chat", true);
    assert!(chat_headers.contains(&("Content-Type".to_string(), "application/json".to_string())));
    assert!(chat_headers.contains(&("Authorization".to_string(), "Bearer sk-chat".to_string(),)));
    assert!(chat_headers.contains(&("X-Custom-Org".to_string(), "euv".to_string())));

    let openai_resp: ModelProviderProfile = sample_profile(
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1",
        "gpt-5",
    );
    let resp_headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&openai_resp, "sk-resp", false);
    assert!(
        !resp_headers
            .iter()
            .any(|(k, _): &(String, String)| k == "Content-Type")
    );
    assert!(resp_headers.contains(&("Authorization".to_string(), "Bearer sk-resp".to_string(),)));

    let mut anth: ModelProviderProfile = sample_profile(
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com",
        "claude-sonnet-4-5",
    );
    let anth_headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&anth, "sk-ant-key", true);
    assert!(anth_headers.contains(&("x-api-key".to_string(), "sk-ant-key".to_string())));
    assert!(anth_headers.contains(&("anthropic-version".to_string(), "2023-06-01".to_string())));
    let _: Option<String> = anth
        .get_mut_custom_headers()
        .insert("Anthropic-Version".to_string(), "2025-01-01".to_string());
    let _: Option<String> = anth
        .get_mut_custom_headers()
        .insert("   ".to_string(), "ignored".to_string());
    let overridden_headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&anth, "sk-ant-key", true);
    let version_matches: Vec<&(String, String)> = overridden_headers
        .iter()
        .filter(|(k, _): &&(String, String)| k.eq_ignore_ascii_case("anthropic-version"))
        .collect();
    assert_eq!(version_matches.len(), 1);
    assert_eq!(version_matches[0].1, "2025-01-01");
    assert!(
        !overridden_headers
            .iter()
            .any(|(k, _): &(String, String)| k.trim().is_empty())
    );

    let gemini: ModelProviderProfile = sample_profile(
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com/v1beta",
        "gemini-2.5-pro",
    );
    let gem_headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&gemini, "gm-key", true);
    assert!(gem_headers.contains(&("x-goog-api-key".to_string(), "gm-key".to_string())));

    let keyless_headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&openai_chat, "", false);
    assert!(
        !keyless_headers
            .iter()
            .any(|(k, _): &(String, String)| k == "Authorization")
    );
}

#[test]
fn build_provider_models_url_and_parse_models_response_cover_all_formats() {
    let openai: ModelProviderProfile = sample_profile(
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1/",
        "gpt-4o",
    );
    let openai_url: String =
        ProviderStepResponse::build_provider_models_url(&openai).expect("valid openai url");
    assert_eq!(openai_url, "https://api.openai.com/v1/models");

    let anth_root: ModelProviderProfile = sample_profile(
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com",
        "claude-sonnet-4-5",
    );
    let anth_url: String =
        ProviderStepResponse::build_provider_models_url(&anth_root).expect("valid anthropic url");
    assert_eq!(anth_url, "https://api.anthropic.com/v1/models");

    let anth_v1: ModelProviderProfile = sample_profile(
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com/v1",
        "claude-sonnet-4-5",
    );
    let anth_v1_url: String =
        ProviderStepResponse::build_provider_models_url(&anth_v1).expect("valid anthropic v1 url");
    assert_eq!(anth_v1_url, "https://api.anthropic.com/v1/models");

    let openai_body: &str = r#"{"data":[{"id":"gpt-4o"},{"id":"o3-mini"},{"id":"gpt-4o"}]}"#;
    let openai_ids: Vec<String> =
        ProviderStepResponse::parse_provider_models_response(&openai_url, openai_body)
            .expect("parse openai models");
    assert_eq!(
        openai_ids,
        vec!["gpt-4o".to_string(), "o3-mini".to_string()]
    );

    let gemini_body: &str =
        r#"{"models":[{"name":"models/gemini-2.5-pro"},{"id":"gemini-2.5-flash"}]}"#;
    let gemini_ids: Vec<String> = ProviderStepResponse::parse_provider_models_response(
        "https://example.test/models",
        gemini_body,
    )
    .expect("parse gemini models");
    assert_eq!(
        gemini_ids,
        vec!["gemini-2.5-flash".to_string(), "gemini-2.5-pro".to_string(),]
    );

    let bad_err: String = ProviderStepResponse::parse_provider_models_response(
        "https://example.test/models",
        "not-json",
    )
    .expect_err("invalid json should fail");
    assert!(bad_err.contains("invalid JSON"));
}

#[test]
fn sse_stream_parser_handles_chunked_multibyte_and_all_four_wire_protocols() {
    let mut chat_parser: ProviderSseStreamParser =
        ProviderSseStreamParser::new(ProviderWireApi::OpenAiChat);
    let mut chat_deltas: String = String::new();
    let mut chat_reason: String = String::new();
    let raw_chat_sse: &str = concat!(
        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"plan \"}}]}\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"world!\",\"tool_calls\":[{\"index\":0,\"id\":\"call_1\",\"function\":{\"name\":\"render_euv_ui\",\"arguments\":\"{\\\"block\\\":{\\\"kind\\\":\\\"Callout\\\"}\"}}]}}]}\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"}\"}}]},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":42,\"completion_tokens\":19}}\n",
        "data: [DONE]\n"
    );
    let bytes: &[u8] = raw_chat_sse.as_bytes();
    for chunk in bytes.chunks(17) {
        chat_parser.push_bytes(chunk, &mut |is_r: bool, s: &str| {
            if is_r {
                chat_reason.push_str(s);
            } else {
                chat_deltas.push_str(s);
            }
        });
    }
    let chat_resp: ProviderStepResponse = chat_parser.finish(&mut |is_r: bool, s: &str| {
        if is_r {
            chat_reason.push_str(s);
        } else {
            chat_deltas.push_str(s);
        }
    });
    assert_eq!(chat_deltas, "Hello world!");
    assert_eq!(chat_reason, "plan ");
    assert_eq!(chat_resp.get_prompt_tokens(), 42);
    assert_eq!(chat_resp.get_completion_tokens(), 19);
    assert_eq!(chat_resp.get_tool_calls().len(), 1);
    assert_eq!(chat_resp.get_tool_calls()[0].get_name(), "render_euv_ui");

    let mut resp_text: String = String::new();
    let mut resp_reason: String = String::new();
    let responses_sse: &str = concat!(
        "data: {\"type\":\"response.reasoning_summary_text.delta\",\"delta\":\"thinking\"}\n",
        "data: {\"type\":\"response.output_text.delta\",\"delta\":\"Hi Web\"}\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\",\"usage\":{\"input_tokens\":10,\"output_tokens\":5}}}\n"
    );
    let resp_out: ProviderStepResponse = ProviderStepResponse::parse_sse_chunk_for_protocol(
        ProviderWireApi::OpenAiResponses,
        responses_sse,
        &mut |is_r: bool, s: &str| {
            if is_r {
                resp_reason.push_str(s);
            } else {
                resp_text.push_str(s);
            }
        },
    );
    assert_eq!(resp_text, "Hi Web");
    assert_eq!(resp_reason, "thinking");
    assert_eq!(resp_out.get_prompt_tokens(), 10);
    assert_eq!(resp_out.get_completion_tokens(), 5);

    let mut anth_text: String = String::new();
    let mut anth_reason: String = String::new();
    let anth_sse: &str = concat!(
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":30,\"output_tokens\":1}}}\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\",\"signature\":\"\"}}\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"step1\"}}\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Claude reply\"}}\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":12}}\n"
    );
    let anth_out: ProviderStepResponse = ProviderStepResponse::parse_sse_chunk_for_protocol(
        ProviderWireApi::AnthropicMessages,
        anth_sse,
        &mut |is_r: bool, s: &str| {
            if is_r {
                anth_reason.push_str(s);
            } else {
                anth_text.push_str(s);
            }
        },
    );
    assert_eq!(anth_text, "Claude reply");
    assert_eq!(anth_reason, "step1");
    assert_eq!(anth_out.get_prompt_tokens(), 30);
    assert_eq!(anth_out.get_completion_tokens(), 12);

    let mut gem_text: String = String::new();
    let mut gem_reason: String = String::new();
    let gem_sse: &str = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hmm\",\"thought\":true}]}}]}\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Gemini reply\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":22,\"candidatesTokenCount\":8}}\n"
    );
    let gem_out: ProviderStepResponse = ProviderStepResponse::parse_sse_chunk_for_protocol(
        ProviderWireApi::GeminiGenerateContent,
        gem_sse,
        &mut |is_r: bool, s: &str| {
            if is_r {
                gem_reason.push_str(s);
            } else {
                gem_text.push_str(s);
            }
        },
    );
    assert_eq!(gem_text, "Gemini reply");
    assert_eq!(gem_reason, "hmm");
    assert_eq!(gem_out.get_prompt_tokens(), 22);
    assert_eq!(gem_out.get_completion_tokens(), 8);
}

#[test]
fn parse_provider_response_detailed_handles_non_streaming_json_and_multimodal_payload() {
    let chat_json: Value = json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {
                "content": "Direct JSON reply"
            }
        }],
        "usage": {
            "prompt_tokens": 11,
            "completion_tokens": 7
        }
    });
    let parsed_chat: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiChat,
        &chat_json,
    );
    assert_eq!(parsed_chat.get_text(), "Direct JSON reply");
    assert_eq!(parsed_chat.get_prompt_tokens(), 11);
    assert_eq!(parsed_chat.get_completion_tokens(), 7);

    let gem_json: Value = json!({
        "candidates": [{
            "finishReason": "MAX_TOKENS",
            "content": { "parts": [{ "text": "Truncated" }] }
        }],
        "usageMetadata": { "promptTokenCount": 5, "candidatesTokenCount": 3 }
    });
    let parsed_gem: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::GeminiGenerateContent,
        &gem_json,
    );
    assert_eq!(parsed_gem.get_text(), "Truncated");
    assert!(parsed_gem.get_was_truncated());

    let profile: ModelProviderProfile = sample_profile(
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1",
        "gpt-4o",
    );
    let mut user_msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::User, "Describe this image".to_string());
    let att: LlmMediaAttachment = LlmMediaAttachment::new(
        "image/png".to_string(),
        "shot.png".to_string(),
        "iVBORw0KGgo=".to_string(),
        String::new(),
    );
    let _: &mut LlmChatMessage = user_msg.set_attachments(vec![att]);
    let web_tools: Vec<Value> = ProviderStepResponse::build_web_client_safe_tool_schemas();
    assert!(!web_tools.is_empty());
    let (url, payload): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &profile,
        &[user_msg],
        &web_tools,
        true,
    );
    assert_eq!(url, "https://api.openai.com/v1/chat/completions");
    assert_eq!(payload["stream"], Value::Bool(true));
    let payload_text: String = payload.to_string();
    assert!(payload_text.contains("data:image/png;base64,iVBORw0KGgo="));
    assert!(payload_text.contains("render_euv_ui"));
}

#[test]
fn format_web_fetch_error_emits_actionable_cors_hint_and_preserves_http_errors() {
    let cors_msg: String = ProviderStepResponse::format_web_fetch_error(
        "https://api.openai.com/v1/chat/completions",
        "TypeError: Failed to fetch",
    );
    assert!(cors_msg.contains("CORS"));
    assert!(cors_msg.contains("proxy"));
    assert!(cors_msg.contains("euv-agent"));
    assert!(!cors_msg.contains("direct native HTTP LLM client requires native host runtime"));

    let load_failed: String = ProviderStepResponse::format_web_fetch_error(
        "https://api.anthropic.com/v1/messages",
        "Load failed",
    );
    assert!(load_failed.contains("CORS"));

    let http_err: String = ProviderStepResponse::format_web_fetch_error(
        "https://api.openai.com/v1/chat/completions",
        "Upstream HTTP 401: invalid api key",
    );
    assert!(http_err.contains("401"));
    assert!(!http_err.contains("CORS"));

    let empty_err: String = ProviderStepResponse::format_web_fetch_error(
        "https://api.openai.com/v1/chat/completions",
        "   ",
    );
    assert!(empty_err.contains("CORS"));
}

#[test]
fn parse_provider_response_detailed_covers_responses_and_anthropic_and_sse_edge_cases() {
    let resp_json: Value = json!({
        "status": "incomplete",
        "incomplete_details": { "reason": "max_output_tokens" },
        "output": [
            { "type": "reasoning", "summary": [{ "text": "sum" }], "content": [{ "text": "body" }] },
            { "type": "message", "content": [{ "text": "partial" }] },
            { "type": "function_call", "call_id": "fc_1", "name": "render_euv_ui", "arguments": "{}" }
        ],
        "usage": { "input_tokens": 9, "output_tokens": 4 }
    });
    let parsed_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiResponses,
        &resp_json,
    );
    assert_eq!(parsed_resp.get_text(), "partial");
    assert!(parsed_resp.get_was_truncated());
    assert_eq!(parsed_resp.get_tool_calls().len(), 1);

    let anth_json: Value = json!({
        "stop_reason": "max_tokens",
        "content": [
            { "type": "thinking", "thinking": "deep", "signature": "sig1" },
            { "type": "redacted_thinking", "data": "enc" },
            { "type": "text", "text": "answer" },
            { "type": "tool_use", "id": "tu_1", "name": "render_euv_ui", "input": {"type":"callout"} }
        ],
        "usage": { "input_tokens": 10, "cache_creation_input_tokens": 2, "cache_read_input_tokens": 3, "output_tokens": 6 }
    });
    let parsed_anth: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::AnthropicMessages,
        &anth_json,
    );
    assert_eq!(parsed_anth.get_text(), "answer");
    assert_eq!(parsed_anth.get_prompt_tokens(), 15);
    assert_eq!(parsed_anth.get_thinking_blocks().len(), 2);
    assert_eq!(parsed_anth.get_tool_calls().len(), 1);

    let mut parser: ProviderSseStreamParser =
        ProviderSseStreamParser::new(ProviderWireApi::AnthropicMessages);
    let mut out_text: String = String::new();
    let mut out_reason: String = String::new();
    parser.push_bytes(&[], &mut |_: bool, _: &str| {});
    let anth_stream: &str = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":5,\"cache_creation_input_tokens\":2,\"cache_read_input_tokens\":3,\"output_tokens\":1}}}\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"init\",\"signature\":\"s0\"}}\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"s1\"}}\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"redacted_thinking\",\"data\":\"rd\"}}\n",
        "data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"tu_2\",\"name\":\"render_euv_ui\",\"input\":{\"type\":\"callout\"}}}\n",
        "data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"type\\\":\\\"callout\\\"}\"}}\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"max_tokens\"},\"usage\":{\"input_tokens\":6,\"cache_creation_input_tokens\":4,\"cache_read_input_tokens\":5,\"output_tokens\":9}}\n",
        "data: {\"type\":\"content_block_delta\",\"index\":3,\"delta\":{\"type\":\"text_delta\",\"text\":\"tail\"}}"
    );
    parser.push_bytes(anth_stream.as_bytes(), &mut |is_r: bool, s: &str| {
        if is_r {
            out_reason.push_str(s);
        } else {
            out_text.push_str(s);
        }
    });
    let final_anth: ProviderStepResponse = parser.finish(&mut |is_r: bool, s: &str| {
        if is_r {
            out_reason.push_str(s);
        } else {
            out_text.push_str(s);
        }
    });
    assert_eq!(out_text, "tail");
    assert_eq!(out_reason, "init");
    assert!(final_anth.get_was_truncated());
    assert_eq!(final_anth.get_tool_calls().len(), 1);
    assert_eq!(final_anth.get_thinking_blocks().len(), 2);

    let mut resp_inc_r: String = String::new();
    let resp_inc: ProviderStepResponse = ProviderStepResponse::parse_sse_chunk_for_protocol(
        ProviderWireApi::OpenAiResponses,
        "data: {\"type\":\"response.incomplete\",\"response\":{\"status\":\"incomplete\",\"output\":[{\"type\":\"reasoning\",\"summary\":[{\"text\":\"why\"}]}]}}\n",
        &mut |is_r: bool, s: &str| {
            if is_r {
                resp_inc_r.push_str(s);
            }
        },
    );
    assert!(resp_inc.get_was_truncated());
    assert_eq!(resp_inc_r, "why");

    let mut gem_calls_text: String = String::new();
    let gem_fc: ProviderStepResponse = ProviderStepResponse::parse_sse_chunk_for_protocol(
        ProviderWireApi::GeminiGenerateContent,
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"render_euv_ui\",\"args\":{\"type\":\"callout\"}},\"thoughtSignature\":\"ts1\"}]},\"finishReason\":\"MAX_TOKENS\"}],\"usageMetadata\":{\"promptTokenCount\":7,\"candidatesTokenCount\":2,\"cachedContentTokenCount\":3}}\n",
        &mut |_: bool, s: &str| {
            gem_calls_text.push_str(s);
        },
    );
    assert!(gem_fc.get_was_truncated());
    assert_eq!(gem_fc.get_cache_read_tokens(), 3);
    assert_eq!(gem_fc.get_tool_calls().len(), 1);
    assert_eq!(gem_fc.get_tool_calls()[0].get_thought_signature(), "ts1");
}

#[test]
fn consume_remote_sse_line_is_public_and_decodes_remote_pc_stream_frames() {
    let delta_wire: RemoteStreamEvent =
        RemoteStreamEvent::from_llm_event(LlmStreamEvent::Delta("from-pc".to_string()));
    let delta_line: String = format!("data: {}", to_string(&delta_wire).expect("encode wire"));
    let mut received: Vec<String> = Vec::new();
    let res: Option<Result<LlmAgentTurnResult, String>> =
        PeerBridgeClient::consume_remote_sse_line(&delta_line, &mut |ev: LlmStreamEvent| {
            if let LlmStreamEvent::Delta(chunk) = ev {
                received.push(chunk);
            }
        })
        .expect("parse remote delta line");
    assert!(res.is_none());
    assert_eq!(received, vec!["from-pc".to_string()]);
}
