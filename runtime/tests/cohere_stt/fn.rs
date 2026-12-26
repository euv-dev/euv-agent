use super::*;

fn push_gguf_str(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

fn push_kv_str(buf: &mut Vec<u8>, key: &str, val: &str) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_STRING.to_le_bytes());
    push_gguf_str(buf, val);
}

fn push_kv_u32(buf: &mut Vec<u8>, key: &str, val: u32) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_UINT32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_i32(buf: &mut Vec<u8>, key: &str, val: i32) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_INT32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_f32(buf: &mut Vec<u8>, key: &str, val: f32) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_FLOAT32.to_le_bytes());
    buf.extend_from_slice(&val.to_le_bytes());
}

fn push_kv_str_array(buf: &mut Vec<u8>, key: &str, vals: &[&str]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_STRING.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        push_gguf_str(buf, v);
    }
}

fn push_kv_i32_array(buf: &mut Vec<u8>, key: &str, vals: &[i32]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_INT32.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    for v in vals {
        buf.extend_from_slice(&v.to_le_bytes());
    }
}

fn push_kv_u8_array(buf: &mut Vec<u8>, key: &str, vals: &[u8]) {
    push_gguf_str(buf, key);
    buf.extend_from_slice(&GGUF_VAL_ARRAY.to_le_bytes());
    buf.extend_from_slice(&GGUF_VAL_UINT8.to_le_bytes());
    buf.extend_from_slice(&(vals.len() as u64).to_le_bytes());
    buf.extend_from_slice(vals);
}

fn push_synth_tensor(
    tensors: &mut Vec<(String, Vec<u64>, Vec<f32>)>,
    name: &str,
    dims: &[u64],
    fill: f32,
) {
    let count: usize = dims.iter().copied().product::<u64>() as usize;
    tensors.push((name.to_string(), dims.to_vec(), vec![fill; count]));
}

fn build_synthetic_cohere_v2_gguf(arch_override: Option<&str>) -> Vec<u8> {
    let mut kv_entries: Vec<u8> = Vec::new();
    let mut kv_count: u64 = 0;
    let arch: &str = arch_override.unwrap_or(COHERE_GGUF_ARCH);
    push_kv_str(&mut kv_entries, COHERE_KV_ARCH, arch);
    kv_count += 1;
    push_kv_u32(&mut kv_entries, GGUF_KEY_GENERAL_ALIGNMENT, 32);
    kv_count += 1;
    push_kv_u8_array(
        &mut kv_entries,
        "tokenizer.ggml.precompiled_charsmap",
        &[1, 2, 3, 4],
    );
    kv_count += 1;
    push_kv_str_array(&mut kv_entries, "tokenizer.ggml.merges", &["a b"]);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_u8");
    kv_entries.extend_from_slice(&GGUF_VAL_UINT8.to_le_bytes());
    kv_entries.push(7);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_i8");
    kv_entries.extend_from_slice(&GGUF_VAL_INT8.to_le_bytes());
    kv_entries.push(0xFE);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_u16");
    kv_entries.extend_from_slice(&GGUF_VAL_UINT16.to_le_bytes());
    kv_entries.extend_from_slice(&12u16.to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_i16");
    kv_entries.extend_from_slice(&GGUF_VAL_INT16.to_le_bytes());
    kv_entries.extend_from_slice(&(-3i16).to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_bool");
    kv_entries.extend_from_slice(&GGUF_VAL_BOOL.to_le_bytes());
    kv_entries.push(1);
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_u64");
    kv_entries.extend_from_slice(&GGUF_VAL_UINT64.to_le_bytes());
    kv_entries.extend_from_slice(&42u64.to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_i64");
    kv_entries.extend_from_slice(&GGUF_VAL_INT64.to_le_bytes());
    kv_entries.extend_from_slice(&(-9i64).to_le_bytes());
    kv_count += 1;
    push_gguf_str(&mut kv_entries, "meta.extra_f64");
    kv_entries.extend_from_slice(&GGUF_VAL_FLOAT64.to_le_bytes());
    kv_entries.extend_from_slice(&1.5f64.to_le_bytes());
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_LAYERS, 1);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_D_MODEL, 4);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_HEADS, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_HEAD_DIM, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_D_FF, 4);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_FFN_SCALE, 0.5);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_RMS_EPS, 1e-5);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_ROPE_THETA, 10_000.0);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_ENC_CONV_KERNEL, 3);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_ENC_BN_EPS, 1e-5);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_FACTOR, 8);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_CHANNELS, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_KERNEL, 3);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_SUB_STRIDE, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_NUM_MELS, 4);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_LAYERS, 1);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_D_MODEL, 4);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_HEADS, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_KV_HEADS, 1);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_HEAD_DIM, 2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_DEC_D_FF, 4);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_DEC_RMS_EPS, 1e-5);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_DEC_ROPE_THETA, 10_000.0);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_VOCAB_SIZE, 8);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_GEN_MAX_LEN, 8);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_EOS_ID, 3);
    kv_count += 1;
    push_kv_i32_array(&mut kv_entries, COHERE_KV_PROMPT_PREFIX, &[0, 1]);
    kv_count += 1;
    push_kv_str_array(&mut kv_entries, COHERE_KV_PROMPT_LANGS, &["en", "zh"]);
    kv_count += 1;
    push_kv_i32_array(&mut kv_entries, COHERE_KV_PROMPT_LANG_IDS, &[4, 5]);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_PROMPT_AUTO_LANG, 6);
    kv_count += 1;
    push_kv_str_array(
        &mut kv_entries,
        COHERE_KV_PROMPT_STYLES,
        &["verbatim", "clean"],
    );
    kv_count += 1;
    push_kv_i32_array(&mut kv_entries, COHERE_KV_PROMPT_STYLE_IDS, &[1, 2]);
    kv_count += 1;
    push_kv_str_array(&mut kv_entries, COHERE_KV_NO_SPACE_LANGS, &["zh"]);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_CHUNK_MAX_S, 1.0);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_CHUNK_OVERLAP_S, 0.2);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_CHUNK_WINDOW, 160);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_SAMPLE_RATE, 16_000);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_N_FFT, 64);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_WIN_LEN, 32);
    kv_count += 1;
    push_kv_i32(&mut kv_entries, COHERE_KV_FE_HOP_LEN, 16);
    kv_count += 1;
    push_kv_f32(&mut kv_entries, COHERE_KV_FE_PREEMPH, 0.97);
    kv_count += 1;
    push_kv_str_array(
        &mut kv_entries,
        GGUF_KEY_TOKENIZER_TOKENS,
        &[
            "<pad>",
            "<bos>",
            "<style>",
            "<|endoftext|>",
            "<|en|>",
            "<|zh|>",
            "<|unklang|>",
            "\u{2581}hello",
        ],
    );
    kv_count += 1;
    push_kv_i32_array(
        &mut kv_entries,
        GGUF_KEY_TOKENIZER_TOKEN_TYPE,
        &[3, 3, 3, 3, 3, 3, 3, 1],
    );
    kv_count += 1;
    let mut tensors: Vec<(String, Vec<u64>, Vec<f32>)> = Vec::new();
    let mut mel_fb: Vec<f32> = vec![0.0; 33 * 4];
    mel_fb[1] = 1.0;
    mel_fb[33 + 2] = 1.0;
    mel_fb[66 + 3] = 1.0;
    mel_fb[99 + 4] = 1.0;
    tensors.push((COHERE_TENSOR_MEL_FB.to_string(), vec![33, 4], mel_fb));
    push_synth_tensor(&mut tensors, COHERE_TENSOR_WINDOW, &[32], 1.0);
    push_synth_tensor(&mut tensors, "ts.ignored.weight", &[4], 0.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_CONV0_W, &[3, 3, 1, 2], 0.05);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_CONV0_B, &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.2.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.2.bias", &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.3.weight",
        &[1, 1, 2, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.3.bias", &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.5.weight",
        &[3, 3, 1, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.5.bias", &[2], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.pre_encode.conv.6.weight",
        &[1, 1, 2, 2],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.pre_encode.conv.6.bias", &[2], 0.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_OUT_W, &[2, 4], 0.05);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_PRE_OUT_B, &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_ff1.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff1.gate_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff1.up_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff1.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff1.down_proj.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_attn.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_q.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_k.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_v.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.attn.linear_out.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.attn.linear_out.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.attn.q_norm.weight", &[2], 1.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.attn.k_norm.weight", &[2], 1.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_conv.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.pointwise1.weight",
        &[4, 8],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.pointwise1.bias", &[8], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.depthwise.weight",
        &[3, 1, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.depthwise.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.weight", &[4], 1.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.running_mean", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.bn.running_var", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.conv.pointwise2.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.conv.pointwise2.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, "enc.blocks.0.norm_ff2.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff2.gate_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff2.up_proj.bias", &[4], 0.0);
    push_synth_tensor(
        &mut tensors,
        "enc.blocks.0.ff2.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, "enc.blocks.0.ff2.down_proj.bias", &[4], 0.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_ENC_FINAL_NORM, &[4], 1.0);
    push_synth_tensor(&mut tensors, COHERE_TENSOR_ENC_DEC_PROJ, &[4, 4], 0.05);
    let mut dec_embed: Vec<f32> = vec![0.01; 4 * 8];
    dec_embed[3 * 4] = 2.0;
    dec_embed[7 * 4 + 1] = 2.5;
    tensors.push((COHERE_TENSOR_DEC_EMBED.to_string(), vec![4, 8], dec_embed));
    push_synth_tensor(&mut tensors, "dec.blocks.0.norm_self.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.q.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.k.weight",
        &[4, 2],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.v.weight",
        &[4, 2],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.out.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.q_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.self_attn.k_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(&mut tensors, "dec.blocks.0.norm_cross.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.q.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.k.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.v.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.out.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.q_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.cross_attn.k_norm.weight",
        &[2],
        1.0,
    );
    push_synth_tensor(&mut tensors, "dec.blocks.0.norm_ff.weight", &[4], 1.0);
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.gate_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.up_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(
        &mut tensors,
        "dec.blocks.0.ffn.down_proj.weight",
        &[4, 4],
        0.05,
    );
    push_synth_tensor(&mut tensors, COHERE_TENSOR_DEC_FINAL_NORM, &[4], 1.0);
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(GGUF_MAGIC);
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&(tensors.len() as u64).to_le_bytes());
    out.extend_from_slice(&kv_count.to_le_bytes());
    out.extend_from_slice(&kv_entries);
    let mut rel_off: u64 = 0;
    let mut data_blob: Vec<u8> = Vec::new();
    for (name, dims, values) in tensors.iter() {
        push_gguf_str(&mut out, name);
        out.extend_from_slice(&(dims.len() as u32).to_le_bytes());
        for d in dims {
            out.extend_from_slice(&d.to_le_bytes());
        }
        out.extend_from_slice(&GGML_TYPE_F32.to_le_bytes());
        out.extend_from_slice(&rel_off.to_le_bytes());
        for v in values {
            data_blob.extend_from_slice(&v.to_le_bytes());
        }
        let rem: usize = data_blob.len() % 32;
        if rem != 0 {
            data_blob.resize(data_blob.len() + (32 - rem), 0);
        }
        rel_off = data_blob.len() as u64;
    }
    let hdr_rem: usize = out.len() % 32;
    if hdr_rem != 0 {
        out.resize(out.len() + (32 - hdr_rem), 0);
    }
    out.extend_from_slice(&data_blob);
    out
}

fn build_wav_bytes(
    format_code: u16,
    channels: u16,
    sample_rate: u32,
    bits: u16,
    pcm: &[u8],
) -> Vec<u8> {
    let mut wav: Vec<u8> = Vec::new();
    let data_bytes: u32 = pcm.len() as u32;
    let block_align: u16 = channels * (bits / 8);
    let byte_rate: u32 = sample_rate * u32::from(block_align);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&format_code.to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    wav.extend_from_slice(pcm);
    wav
}

#[test]
fn test_ggml_quant_type_codes_and_sizes() {
    assert_eq!(GgmlQuantType::from_gguf_code(0), Ok(GgmlQuantType::F32));
    assert_eq!(GgmlQuantType::from_gguf_code(1), Ok(GgmlQuantType::F16));
    assert_eq!(GgmlQuantType::from_gguf_code(2), Ok(GgmlQuantType::Q4_0));
    assert_eq!(GgmlQuantType::from_gguf_code(8), Ok(GgmlQuantType::Q8_0));
    assert_eq!(GgmlQuantType::from_gguf_code(10), Ok(GgmlQuantType::Q2K));
    assert_eq!(GgmlQuantType::from_gguf_code(11), Ok(GgmlQuantType::Q3K));
    assert_eq!(GgmlQuantType::from_gguf_code(12), Ok(GgmlQuantType::Q4K));
    assert_eq!(GgmlQuantType::from_gguf_code(13), Ok(GgmlQuantType::Q5K));
    assert_eq!(GgmlQuantType::from_gguf_code(14), Ok(GgmlQuantType::Q6K));
    assert_eq!(GgmlQuantType::from_gguf_code(30), Ok(GgmlQuantType::Bf16));
    assert!(GgmlQuantType::from_gguf_code(999).is_err());
    assert_eq!(GgmlQuantType::Q4K.row_bytes(768), Ok(3 * 144));
    assert_eq!(GgmlQuantType::Q5K.row_bytes(2304), Ok(9 * 176));
    assert_eq!(GgmlQuantType::Q6K.row_bytes(1024), Ok(4 * 210));
    assert_eq!(GgmlQuantType::Q8_0.row_bytes(768), Ok(24 * 34));
    assert!(GgmlQuantType::Q4K.row_bytes(100).is_err());
    assert!(GgmlQuantType::Q4_0.row_bytes(17).is_err());
}

#[test]
fn test_f16_bf16_and_all_dequantizers() {
    assert!((f16_to_f32(0x3C00) - 1.0).abs() < 1e-6);
    assert!((f16_to_f32(0xC000) + 2.0).abs() < 1e-6);
    assert_eq!(f16_to_f32(0x0000), 0.0);
    assert!(f16_to_f32(0x0001) > 0.0);
    assert!(f16_to_f32(0x7C00).is_infinite());
    assert!(f16_to_f32(0x7E00).is_nan());
    assert!((bf16_to_f32(0x3F80) - 1.0).abs() < 1e-6);
    let mut f32_bytes: Vec<u8> = Vec::new();
    f32_bytes.extend_from_slice(&1.5f32.to_le_bytes());
    f32_bytes.extend_from_slice(&(-2.25f32).to_le_bytes());
    let mut out2: [f32; 2] = [0.0; 2];
    assert!(dequantize_row(GgmlQuantType::F32, &f32_bytes, &mut out2).is_ok());
    assert!((out2[0] - 1.5).abs() < 1e-6);
    assert!((out2[1] + 2.25).abs() < 1e-6);
    let mut f16_bytes: Vec<u8> = Vec::new();
    f16_bytes.extend_from_slice(&0x3C00u16.to_le_bytes());
    f16_bytes.extend_from_slice(&0xC000u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::F16, &f16_bytes, &mut out2).is_ok());
    assert!((out2[0] - 1.0).abs() < 1e-6);
    assert!((out2[1] + 2.0).abs() < 1e-6);
    let mut bf16_bytes: Vec<u8> = Vec::new();
    bf16_bytes.extend_from_slice(&0x3F80u16.to_le_bytes());
    bf16_bytes.extend_from_slice(&0xBF80u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Bf16, &bf16_bytes, &mut out2).is_ok());
    assert!((out2[0] - 1.0).abs() < 1e-6);
    assert!((out2[1] + 1.0).abs() < 1e-6);
    let mut q8_blk: Vec<u8> = vec![0u8; 34];
    q8_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q8_blk[2] = 5;
    q8_blk[3] = (-3i8) as u8;
    let mut out32: [f32; 32] = [0.0; 32];
    assert!(dequantize_row(GgmlQuantType::Q8_0, &q8_blk, &mut out32).is_ok());
    assert!((out32[0] - 5.0).abs() < 1e-5);
    assert!((out32[1] + 3.0).abs() < 1e-5);
    let mut q4_0_blk: Vec<u8> = vec![0u8; 18];
    q4_0_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q4_0_blk[2] = 0xA9;
    assert!(dequantize_row(GgmlQuantType::Q4_0, &q4_0_blk, &mut out32).is_ok());
    assert!((out32[0] - 1.0).abs() < 1e-5);
    assert!((out32[16] - 2.0).abs() < 1e-5);
    let mut out256: [f32; 256] = [0.0; 256];
    let q2k_blk: Vec<u8> = vec![0u8; 84];
    assert!(dequantize_row(GgmlQuantType::Q2K, &q2k_blk, &mut out256).is_ok());
    let mut q3k_blk: Vec<u8> = vec![0u8; 110];
    q3k_blk[0] = 0xFF;
    q3k_blk[32] = 0xFF;
    q3k_blk[96] = 0x33;
    q3k_blk[108..110].copy_from_slice(&0x3C00u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Q3K, &q3k_blk, &mut out256).is_ok());
    let mut q4k_blk: Vec<u8> = vec![0u8; 144];
    q4k_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q4k_blk[4] = 2;
    q4k_blk[16] = 0x03;
    assert!(dequantize_row(GgmlQuantType::Q4K, &q4k_blk, &mut out256).is_ok());
    assert!((out256[0] - 6.0).abs() < 1e-5);
    let mut q5k_blk: Vec<u8> = vec![0u8; 176];
    q5k_blk[0..2].copy_from_slice(&0x3C00u16.to_le_bytes());
    q5k_blk[4] = 1;
    q5k_blk[16] = 1;
    q5k_blk[48] = 2;
    assert!(dequantize_row(GgmlQuantType::Q5K, &q5k_blk, &mut out256).is_ok());
    assert!((out256[0] - 18.0).abs() < 1e-5);
    let mut q6k_blk: Vec<u8> = vec![0u8; 210];
    q6k_blk[0] = 0x01;
    q6k_blk[128] = 0x02;
    q6k_blk[192] = 1;
    q6k_blk[208..210].copy_from_slice(&0x3C00u16.to_le_bytes());
    assert!(dequantize_row(GgmlQuantType::Q6K, &q6k_blk, &mut out256).is_ok());
    assert!((out256[0] - 1.0).abs() < 1e-5);
    assert!(dequantize_row(GgmlQuantType::F32, &[0u8; 3], &mut out2).is_err());
}

#[test]
fn test_linear_quant_and_wav_mel_detokenizer_contracts() {
    let mut w_data: Vec<u8> = Vec::new();
    let weights: [f32; 20] = [
        1.0, 2.0, 3.0, 4.0, 2.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 2.0, -1.0, 1.0, -1.0, 1.0, 0.5, 0.5,
        0.5, 0.5,
    ];
    for w in weights {
        w_data.extend_from_slice(&w.to_le_bytes());
    }
    let qt: QuantTensor = QuantTensor {
        dims: vec![4, 5],
        quant: GgmlQuantType::F32,
        data: w_data,
    };
    let bias: [f32; 5] = [0.5, -0.5, 1.0, 2.0, 0.0];
    let x: [f32; 20] = [
        1.0, 1.0, 1.0, 1.0, 2.0, 0.0, 1.0, -1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
        1.0, 0.0,
    ];
    let mut y: [f32; 25] = [0.0; 25];
    linear_quant(&qt, Some(&bias), &x, 5, &mut y, 2);
    assert!((y[0] - 10.5).abs() < 1e-5);
    assert!((y[1] - 2.5).abs() < 1e-5);
    assert!((y[2] - 4.0).abs() < 1e-5);
    assert!((y[3] - 2.0).abs() < 1e-5);
    assert!((y[4] - 2.0).abs() < 1e-5);
    assert!((y[5] - 1.5).abs() < 1e-5);
    let vocab: Vec<String> = vec![
        "<unk>".to_string(),
        "<|endoftext|>".to_string(),
        "\u{2581}Hello".to_string(),
        "\u{2581}world".to_string(),
        "<0xE4>".to_string(),
        "<0xB8>".to_string(),
        "<0xAD>".to_string(),
    ];
    let types: Vec<i32> = vec![2, 3, 1, 1, 6, 6, 6];
    let decoded: String = detokenize_cohere_ids(&[1, 2, 3, 4, 5, 6, 0], &vocab, &types);
    assert_eq!(decoded, "Hello world中");
    let langs: Vec<String> = vec!["en".to_string(), "zh".to_string(), "ja".to_string()];
    assert_eq!(
        normalize_cohere_language("zh-CN", &langs).as_deref(),
        Some("zh")
    );
    assert_eq!(
        normalize_cohere_language("en-US", &langs).as_deref(),
        Some("en")
    );
    assert_eq!(normalize_cohere_language("auto", &langs), None);
    assert!(is_cjk_or_kana_dominant("你好世界"));
    assert!(!is_cjk_or_kana_dominant("Hello world"));
    let pcm_40s: Vec<f32> = vec![0.01; 16_000 * 40];
    let spans: Vec<(usize, usize)> = split_audio_chunks_energy(&pcm_40s, 16_000, 35.0, 5.0, 1600);
    assert_eq!(spans.len(), 2);
    assert_eq!(spans[0].0, 0);
    assert_eq!(spans[1].1, pcm_40s.len());
    let mut pcm16: Vec<u8> = Vec::new();
    for _ in 0..400 {
        pcm16.extend_from_slice(&1000i16.to_le_bytes());
    }
    let wav16: Vec<u8> = build_wav_bytes(1, 1, 16_000, 16, &pcm16);
    let decoded16: Vec<f32> = decode_wav_to_16k_mono_f32(&wav16).unwrap();
    assert_eq!(decoded16.len(), 400);
    assert!((decoded16[0] - (1000.0 / 32_768.0)).abs() < 1e-4);
    let mut pcm24: Vec<u8> = Vec::new();
    for _ in 0..48 {
        pcm24.extend_from_slice(&[0x00, 0x00, 0x40, 0x00, 0x00, 0x40]);
    }
    let wav24: Vec<u8> = build_wav_bytes(1, 2, 48_000, 24, &pcm24);
    let decoded24: Vec<f32> = decode_wav_to_16k_mono_f32(&wav24).unwrap();
    assert_eq!(decoded24.len(), 16);
    let mut pcm32: Vec<u8> = Vec::new();
    for _ in 0..16 {
        pcm32.extend_from_slice(&(1_073_741_824i32).to_le_bytes());
    }
    let wav32: Vec<u8> = build_wav_bytes(1, 1, 16_000, 32, &pcm32);
    assert_eq!(decode_wav_to_16k_mono_f32(&wav32).unwrap().len(), 16);
    let mut pcmf32: Vec<u8> = Vec::new();
    for _ in 0..16 {
        pcmf32.extend_from_slice(&0.25f32.to_le_bytes());
    }
    let wavf32: Vec<u8> = build_wav_bytes(3, 1, 16_000, 32, &pcmf32);
    assert_eq!(decode_wav_to_16k_mono_f32(&wavf32).unwrap().len(), 16);
    assert!(decode_wav_to_16k_mono_f32(b"BAD_WAV").is_err());
    let bad_codec: Vec<u8> = build_wav_bytes(7, 1, 16_000, 8, &[0u8; 16]);
    assert!(decode_wav_to_16k_mono_f32(&bad_codec).is_err());
    let resampled: Vec<f32> =
        CohereTranscribeModel::resample_mono_linear(&[0.0, 1.0, 0.0], 32_000, 16_000);
    assert!(!resampled.is_empty());
}

#[test]
fn test_synthetic_cohere_v2_gguf_full_inference_cache_and_voice_engine() {
    let gguf_bytes: Vec<u8> = build_synthetic_cohere_v2_gguf(None);
    let model: CohereTranscribeModel = CohereTranscribeModel::from_gguf_bytes(&gguf_bytes).unwrap();
    assert_eq!(
        model.supported_languages(),
        &["en".to_string(), "zh".to_string()]
    );
    assert!(CohereTranscribeModel::from_gguf_bytes(b"BAD!").is_err());
    let wrong_arch: Vec<u8> = build_synthetic_cohere_v2_gguf(Some("whisper"));
    assert!(CohereTranscribeModel::from_gguf_bytes(&wrong_arch).is_err());
    assert!(model.transcribe_pcm_f32(&[], "en-US", true).is_ok());
    let short_pcm: Vec<f32> = (0..1_600)
        .map(|i: usize| ((i as f32) * 0.05).sin() * 0.25)
        .collect();
    let en_out: String = model.transcribe_pcm_f32(&short_pcm, "en-US", true).unwrap();
    let zh_out: String = model
        .transcribe_pcm_f32(&short_pcm, "zh-CN", false)
        .unwrap();
    let auto_out: String = model.transcribe_pcm_f32(&short_pcm, "auto", true).unwrap();
    assert!(en_out.len() <= 64 && zh_out.len() <= 64 && auto_out.len() <= 64);
    let long_pcm: Vec<f32> = (0..20_000)
        .map(|i: usize| ((i as f32) * 0.03).sin() * 0.2)
        .collect();
    let multi_en: String = model.transcribe_pcm_f32(&long_pcm, "en-US", true).unwrap();
    let multi_zh: String = model.transcribe_pcm_f32(&long_pcm, "zh-CN", false).unwrap();
    assert!(multi_en.len() <= 128 && multi_zh.len() <= 128);
    let mut pcm16: Vec<u8> = Vec::new();
    for s in short_pcm.iter() {
        pcm16.extend_from_slice(&((s * 16_000.0) as i16).to_le_bytes());
    }
    let wav_bytes: Vec<u8> = build_wav_bytes(1, 1, 16_000, 16, &pcm16);
    assert!(
        model
            .transcribe_wav_bytes(&wav_bytes, "en-US", true)
            .is_ok()
    );
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir: PathBuf = make_temp_dir("cohere-synth-e2e");
        let spec: BuiltInVoiceModelSpec =
            VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).unwrap();
        let model_dir: PathBuf = dir.join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO);
        fs::create_dir_all(&model_dir).unwrap();
        let model_path: PathBuf = model_dir.join(spec.get_filename().as_str());
        fs::write(&model_path, &gguf_bytes).unwrap();
        let wav_path: PathBuf = dir.join("clip.wav");
        fs::write(&wav_path, &wav_bytes).unwrap();
        let cached1: Arc<CohereTranscribeModel> =
            load_or_get_cached_cohere_model(&model_path).unwrap();
        let cached2: Arc<CohereTranscribeModel> =
            load_or_get_cached_cohere_model(&model_path).unwrap();
        assert!(Arc::ptr_eq(&cached1, &cached2));
        assert!(
            CohereTranscribeModel::transcribe_wav_file(&model_path, &wav_path, "en-US", true)
                .is_ok()
        );
        assert!(CohereTranscribeModel::from_gguf_path(&dir.join("missing.gguf")).is_err());
        let handle: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), dir.clone());
        assert!(handle.has_local_stt_capi_ready());
        let res: VoiceTranscriptionResult = handle.transcribe_audio_file(&wav_path).unwrap();
        assert_eq!(
            res.get_model_id().as_str(),
            VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO
        );
        assert_eq!(
            res.get_backend_label().as_str(),
            VOICE_BACKEND_LOCAL_COHERE_STT
        );
        let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    }
}

#[test]
fn test_cohere_parallel_matmul_edge_cases_and_bundled_discovery() {
    let in_dim: usize = 16;
    let out_dim: usize = 129;
    let mut w_data: Vec<u8> = Vec::with_capacity(in_dim * out_dim * 4);
    for r in 0..out_dim {
        for c in 0..in_dim {
            let val: f32 = if c == (r % in_dim) { 1.0 } else { 0.0 };
            w_data.extend_from_slice(&val.to_le_bytes());
        }
    }
    let qt: QuantTensor = QuantTensor {
        dims: vec![in_dim, out_dim],
        quant: GgmlQuantType::F32,
        data: w_data,
    };
    let mut empty_out: [f32; 0] = [];
    linear_quant(&qt, None, &[], 0, &mut empty_out, 2);
    let x1: Vec<f32> = (0..in_dim).map(|i: usize| (i + 1) as f32).collect();
    let mut y1: Vec<f32> = vec![0.0; out_dim];
    linear_quant(&qt, None, &x1, 1, &mut y1, 2);
    assert!((y1[0] - 1.0).abs() < 1e-5);
    assert!((y1[128] - 1.0).abs() < 1e-5);
    let seq_len: usize = 5;
    let mut x5: Vec<f32> = Vec::with_capacity(seq_len * in_dim);
    for t in 0..seq_len {
        for c in 0..in_dim {
            x5.push((t + c + 1) as f32);
        }
    }
    let bias: Vec<f32> = vec![0.5; out_dim];
    let mut y5: Vec<f32> = vec![0.0; seq_len * out_dim];
    linear_quant(&qt, Some(&bias), &x5, seq_len, &mut y5, 2);
    assert!((y5[0] - 1.5).abs() < 1e-5);
    assert!((y5[4 * out_dim + 128] - 5.5).abs() < 1e-5);
    let mut bad_ver: Vec<u8> = Vec::new();
    bad_ver.extend_from_slice(GGUF_MAGIC);
    bad_ver.extend_from_slice(&99u32.to_le_bytes());
    bad_ver.extend_from_slice(&0u64.to_le_bytes());
    bad_ver.extend_from_slice(&0u64.to_le_bytes());
    assert!(CohereTranscribeModel::from_gguf_bytes(&bad_ver).is_err());
    let mut huge_hdr: Vec<u8> = Vec::new();
    huge_hdr.extend_from_slice(GGUF_MAGIC);
    huge_hdr.extend_from_slice(&3u32.to_le_bytes());
    huge_hdr.extend_from_slice(&1_000_000u64.to_le_bytes());
    huge_hdr.extend_from_slice(&0u64.to_le_bytes());
    assert!(CohereTranscribeModel::from_gguf_bytes(&huge_hdr).is_err());
    assert_eq!(cohere_subsample_stage_len(0, 3, 2), 0);
    assert_eq!(cohere_subsample_stage_len(1, 4, 2), 0);
    let vocab: Vec<String> = vec![
        "<0x+a>".to_string(),
        "<0x6a>".to_string(),
        "<0xFF>".to_string(),
        "<0xZZ>".to_string(),
        "\u{2581}ok".to_string(),
    ];
    let types: Vec<i32> = vec![6, 6, 6, 1, 1];
    let dec_edge: String = detokenize_cohere_ids(&[-1, 99, 0, 1, 2, 3, 4], &vocab, &types);
    assert!(dec_edge.contains("ok"));
    let langs: Vec<String> = vec![
        "en".to_string(),
        "zh".to_string(),
        "ja".to_string(),
        "ko".to_string(),
        "fr".to_string(),
        "de".to_string(),
        "es".to_string(),
        "pt".to_string(),
        "it".to_string(),
        "nl".to_string(),
        "pl".to_string(),
        "ar".to_string(),
        "vi".to_string(),
        "el".to_string(),
    ];
    assert_eq!(
        normalize_cohere_language("cmn-Hans", &langs).as_deref(),
        Some("zh")
    );
    assert_eq!(
        normalize_cohere_language("yue", &langs).as_deref(),
        Some("zh")
    );
    assert_eq!(
        normalize_cohere_language("pt-BR", &langs).as_deref(),
        Some("pt")
    );
    assert_eq!(normalize_cohere_language("xx-YY", &langs), None);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir: PathBuf = make_temp_dir("cohere-discovery-cov");
        let spec: BuiltInVoiceModelSpec =
            VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).unwrap();
        let nested_dir: PathBuf = dir.join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO);
        fs::create_dir_all(&nested_dir).unwrap();
        let alt_gguf: PathBuf = nested_dir.join("alt-cohere.gguf");
        fs::write(&alt_gguf, b"GGUF").unwrap();
        let found: PathBuf = resolve_voice_model_path(&dir, &spec);
        assert_eq!(found, alt_gguf);
        assert!(!bundled_voice_model_search_dirs().is_empty());
        let empty_dir: PathBuf = make_temp_dir("cohere-capi-branches");
        let h_missing: VoiceEngineHandle =
            VoiceEngineHandle::new(VoiceConfig::default(), empty_dir.clone());
        let _: bool = h_missing.has_local_stt_capi_ready();
        let mut sv_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig =
            sv_cfg.set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string());
        let h_sv: VoiceEngineHandle = VoiceEngineHandle::new(sv_cfg, empty_dir.clone());
        let _: bool = h_sv.has_local_stt_capi_ready();
        let mut unk_cfg: VoiceConfig = VoiceConfig::default();
        let _: &mut VoiceConfig = unk_cfg.set_active_stt_model_id("nonexistent-stt".to_string());
        let h_unk: VoiceEngineHandle = VoiceEngineHandle::new(unk_cfg, empty_dir.clone());
        let _: bool = h_unk.has_local_stt_capi_ready();
        let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
        let _: Result<(), io::Error> = fs::remove_dir_all(&empty_dir);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn test_cohere_transcribe_real_en_and_zh_fixtures_when_present() {
    let spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO).unwrap();
    let model_path: PathBuf = default_voice_models_dir()
        .join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO)
        .join(spec.get_filename().as_str());
    let Ok(en_wav_str) = env::var("EUV_COHERE_TEST_EN_WAV") else {
        return;
    };
    let Ok(zh_wav_str) = env::var("EUV_COHERE_TEST_ZH_WAV") else {
        return;
    };
    let en_wav: PathBuf = PathBuf::from(en_wav_str);
    let zh_wav: PathBuf = PathBuf::from(zh_wav_str);
    if !model_path.is_file() || !en_wav.is_file() || !zh_wav.is_file() {
        return;
    }
    let model: CohereTranscribeModel = CohereTranscribeModel::from_gguf_path(&model_path).unwrap();
    assert_eq!(model.supported_languages().len(), 14);
    let en_bytes: Vec<u8> = fs::read(&en_wav).unwrap();
    let en_text: String = model
        .transcribe_wav_bytes(&en_bytes, "en-US", false)
        .unwrap();
    let zh_bytes: Vec<u8> = fs::read(&zh_wav).unwrap();
    let zh_text: String = model
        .transcribe_wav_bytes(&zh_bytes, "zh-CN", false)
        .unwrap();
    let en_lower: String = en_text.to_ascii_lowercase();
    assert!(en_lower.contains("congress"));
    assert!(en_lower.contains("2005"));
    assert!(en_lower.contains("fbi"));
    assert!(zh_text.contains("恐龙"));
    assert!(zh_text.contains("羽毛"));
}
