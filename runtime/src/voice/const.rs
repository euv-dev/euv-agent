#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TMP_EXT: &str = "tmp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PART_EXT: &str = "part";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_EXT: &str = "wav";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MP3_EXT: &str = "mp3";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SWIFT_EXT: &str = "swift";

pub(crate) const VOICE_LANG_ZH_CN: &str = "zh-CN";

pub(crate) const VOICE_LANG_ZH_TW: &str = "zh-TW";

pub(crate) const VOICE_LANG_ZH_HK: &str = "zh-HK";

pub(crate) const VOICE_LANG_EN_US: &str = "en-US";

pub(crate) const VOICE_LANG_EN_GB: &str = "en-GB";

pub(crate) const VOICE_LANG_JA_JP: &str = "ja-JP";

pub(crate) const VOICE_LANG_AUTO: &str = "auto";

pub(crate) const VOICE_SIZE_BUILTIN: &str = "Built-in";

pub(crate) const VOICE_SIZE_CLOUD_API: &str = "Cloud API";

pub(crate) const VOICE_SIZE_KOKORO_82M: &str = "326 MB";

pub(crate) const VOICE_SIZE_WHISPER_TINY: &str = "75 MB";

pub(crate) const VOICE_SIZE_WHISPER_BASE: &str = "142 MB";

pub(crate) const VOICE_SIZE_WHISPER_SMALL: &str = "466 MB";

pub(crate) const VOICE_NAME_OS_TTS_ZH: &str = "macOS Built-in Chinese TTS";

pub(crate) const VOICE_DESC_OS_TTS_ZH: &str = "Offline macOS system Chinese speech synthesis (Tingting / zh-CN). Ready out-of-the-box with zero API key or download.";

pub(crate) const VOICE_NAME_OS_TTS_EN: &str = "macOS Built-in English TTS";

pub(crate) const VOICE_DESC_OS_TTS_EN: &str = "Offline macOS system English speech synthesis (Samantha / en-US). Ready out-of-the-box with zero API key or download.";

pub(crate) const VOICE_NAME_KOKORO_82M: &str = "Kokoro-82M Local Neural TTS";

pub(crate) const VOICE_DESC_KOKORO_82M: &str = "Compact 82M-parameter local ONNX neural TTS model stored under ~/.euv-agent/models/voice/ for expressive offline speech.";

pub(crate) const VOICE_URL_KOKORO_82M: &str =
    "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/onnx/model.onnx";

pub(crate) const VOICE_FILE_KOKORO_82M: &str = "kokoro-82m-v1.0.onnx";

pub(crate) const VOICE_NAME_API_TTS: &str = "OpenAI-Compatible Audio Speech";

pub(crate) const VOICE_DESC_API_TTS: &str = "Remote neural TTS via OpenAI-compatible /v1/audio/speech endpoint (supports OpenAI, Azure, SiliconFlow, and local OpenAI-compatible servers).";

pub(crate) const VOICE_NAME_APPLE_STT: &str = "macOS On-Device Apple Speech";

pub(crate) const VOICE_DESC_APPLE_STT: &str = "Offline macOS Speech.framework (SFSpeechRecognizer) supporting zh-CN, en-US, and multilingual dictation with zero API key or download.";

pub(crate) const VOICE_NAME_WHISPER_TINY: &str = "Whisper Tiny (Local GGML)";

pub(crate) const VOICE_DESC_WHISPER_TINY: &str = "Ultra-fast 75 MB multilingual Whisper Tiny GGML weights executed locally via whisper-cli / whisper-cpp.";

pub(crate) const VOICE_URL_WHISPER_TINY: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin";

pub(crate) const VOICE_FILE_WHISPER_TINY: &str = "ggml-tiny.bin";

pub(crate) const VOICE_NAME_WHISPER_BASE: &str = "Whisper Base (Local GGML)";

pub(crate) const VOICE_DESC_WHISPER_BASE: &str = "Balanced 142 MB multilingual Whisper Base GGML weights offering higher accuracy for local offline transcription.";

pub(crate) const VOICE_URL_WHISPER_BASE: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin";

pub(crate) const VOICE_FILE_WHISPER_BASE: &str = "ggml-base.bin";

pub(crate) const VOICE_NAME_WHISPER_SMALL: &str = "Whisper Small (Local GGML)";

pub(crate) const VOICE_DESC_WHISPER_SMALL: &str = "High-accuracy 466 MB multilingual Whisper Small GGML weights for Chinese and English technical dictation.";

pub(crate) const VOICE_URL_WHISPER_SMALL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin";

pub(crate) const VOICE_FILE_WHISPER_SMALL: &str = "ggml-small.bin";

pub(crate) const VOICE_NAME_API_STT: &str = "OpenAI-Compatible Transcriptions";

pub(crate) const VOICE_DESC_API_STT: &str = "Remote speech recognition via OpenAI-compatible /v1/audio/transcriptions endpoint (Whisper / SenseVoice / Groq / local server).";

pub(crate) const VOICE_OPENAI_DEFAULT_VOICE: &str = "alloy";

pub(crate) const VOICE_OPENAI_FORMAT_MP3: &str = "mp3";

pub(crate) const VOICE_OPENAI_FORMAT_WAV: &str = "wav";

pub(crate) const VOICE_JSON_FIELD_MODEL: &str = "model";

pub(crate) const VOICE_JSON_FIELD_INPUT: &str = "input";

pub(crate) const VOICE_JSON_FIELD_VOICE: &str = "voice";

pub(crate) const VOICE_JSON_FIELD_SPEED: &str = "speed";

pub(crate) const VOICE_JSON_FIELD_RESPONSE_FORMAT: &str = "response_format";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_JSON_FIELD_TEXT: &str = "text";

/// Default RFC 7578 multipart boundary prefix for `/v1/audio/transcriptions` requests.
pub const VOICE_MULTIPART_BOUNDARY_PREFIX: &str = "euv-agent-voice-boundary-";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_OPENAI_SPEECH_PATH: &str = "/audio/speech";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_OPENAI_TRANSCRIPTIONS_PATH: &str = "/audio/transcriptions";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_CONTENT_TYPE: &str = "Content-Type";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_AUTHORIZATION: &str = "Authorization";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CONTENT_TYPE_JSON: &str = "application/json";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_MACOS_SAY: &str = "macOS Built-in TTS (say)";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_APPLE_SPEECH: &str = "macOS Apple Speech (SFSpeechRecognizer)";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_NEURAL_TTS: &str = "Local Neural TTS";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_WHISPER: &str = "Local Whisper GGML";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_OPENAI_TTS: &str = "OpenAI-Compatible /v1/audio/speech";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_OPENAI_STT: &str = "OpenAI-Compatible /v1/audio/transcriptions";

pub(crate) const VOICE_MACOS_BASE_WPM: f32 = 180.0;

pub(crate) const VOICE_MACOS_MIN_WPM: u32 = 90;

pub(crate) const VOICE_MACOS_MAX_WPM: u32 = 360;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HTTP_TIMEOUT_SECS: u64 = 120;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DOWNLOAD_TIMEOUT_SECS: u64 = 600;

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_SAY: &str = "say";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_AFPLAY: &str = "afplay";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_SWIFT: &str = "swift";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_WHISPER_CLI: &str = "whisper-cli";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_WHISPER_CPP: &str = "whisper-cpp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_KOKORO_TTS: &str = "kokoro-tts";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_PIPER: &str = "piper";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SAY_DATA_FORMAT_16K_WAV: &str = "--data-format=LEI16@16000";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DEFAULT_AUDIO_FILENAME: &str = "audio.wav";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TEMP_FILE_PREFIX: &str = "euv-agent-voice";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEM_NEURAL_TTS: &str = "neural-tts";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEM_API_TTS: &str = "api-tts";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_STEM_MIC: &str = "mic";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ENV_PATH: &str = "PATH";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARG_MODEL: &str = "--model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARG_OUTPUT: &str = "--output";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARG_OUTPUT_FILE: &str = "--output_file";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SWIFT_RECORD_SCRIPT_NAME: &str = "euv_agent_voice_record_v1";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SWIFT_STT_SCRIPT_NAME: &str = "euv_agent_voice_stt_v1";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SWIFT_RECORD_SCRIPT: &str = r#"import Foundation
import AVFoundation

guard CommandLine.arguments.count >= 2 else {
    fputs("missing output wav path\n", stderr)
    exit(2)
}
let outUrl = URL(fileURLWithPath: CommandLine.arguments[1])
let settings: [String: Any] = [
    AVFormatIDKey: Int(kAudioFormatLinearPCM),
    AVSampleRateKey: 16000.0,
    AVNumberOfChannelsKey: 1,
    AVLinearPCMBitDepthKey: 16,
    AVLinearPCMIsFloatKey: false,
    AVLinearPCMIsBigEndianKey: false
]
do {
    let recorder = try AVAudioRecorder(url: outUrl, settings: settings)
    guard recorder.prepareToRecord(), recorder.record() else {
        fputs("failed to start AVAudioRecorder (check macOS Microphone permission)\n", stderr)
        exit(1)
    }
    FileHandle.standardOutput.write(Data("READY\n".utf8))
    let _ = FileHandle.standardInput.readDataToEndOfFile()
    recorder.stop()
    exit(0)
} catch {
    fputs("AVAudioRecorder error: \(error.localizedDescription)\n", stderr)
    exit(1)
}
"#;

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SWIFT_STT_SCRIPT: &str = r#"import Foundation
import Speech

guard CommandLine.arguments.count >= 3 else {
    fputs("usage: stt <audio_path> <locale>\n", stderr)
    exit(2)
}
let audioUrl = URL(fileURLWithPath: CommandLine.arguments[1])
let rawLocale = CommandLine.arguments[2]
let localeId = rawLocale == "auto" || rawLocale.isEmpty ? Locale.current.identifier : rawLocale
let authSem = DispatchSemaphore(value: 0)
var authStatus: SFSpeechRecognizerAuthorizationStatus = .notDetermined
SFSpeechRecognizer.requestAuthorization { status in
    authStatus = status
    authSem.signal()
}
_ = authSem.wait(timeout: .now() + 10.0)
guard authStatus == .authorized else {
    fputs("Apple Speech Recognition permission not authorized (grant access in macOS Privacy & Security -> Speech Recognition)\n", stderr)
    exit(3)
}
guard let recognizer = SFSpeechRecognizer(locale: Locale(identifier: localeId)), recognizer.isAvailable else {
    fputs("SFSpeechRecognizer unavailable for locale \(localeId)\n", stderr)
    exit(4)
}
let request = SFSpeechURLRecognitionRequest(url: audioUrl)
request.shouldReportPartialResults = false
if recognizer.supportsOnDeviceRecognition {
    request.requiresOnDeviceRecognition = true
}
var finished = false
var finalText = ""
var finalError: String? = nil
let task = recognizer.recognitionTask(with: request) { result, error in
    if let res = result, res.isFinal {
        finalText = res.bestTranscription.formattedString
        finished = true
    } else if let err = error {
        finalError = err.localizedDescription
        finished = true
    }
}
let deadline = Date().addingTimeInterval(30.0)
while !finished && Date() < deadline {
    RunLoop.current.run(mode: .default, before: Date().addingTimeInterval(0.05))
}
if !finished {
    task.cancel()
    fputs("Apple Speech recognition timed out after 30s\n", stderr)
    exit(5)
}
if let err = finalError, finalText.isEmpty {
    fputs("Apple Speech recognition error: \(err)\n", stderr)
    exit(6)
}
print(finalText)
"#;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_EMPTY_TEXT: &str = "text to synthesize must not be empty";

#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_VOICE_WASM_UNSUPPORTED: &str =
    "local native voice synthesis and recording are unavailable on wasm32";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_NO_DOWNLOAD_URL: &str =
    "selected voice model does not have a downloadable local weight file";

pub(crate) const ERR_VOICE_MODEL_NOT_FOUND: &str = "voice model id not found in built-in catalog";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_AUDIO_MISSING: &str = "audio file for transcription does not exist";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_ALREADY_RECORDING: &str = "microphone recording is already active";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_NOT_RECORDING: &str = "no active microphone recording to stop";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_API_KEY_MISSING: &str =
    "OpenAI-compatible voice backend requires a non-empty api_key";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_LOCAL_WHISPER_CLI_MISSING: &str = "local Whisper weights are installed, but neither `whisper-cli` nor `whisper-cpp` was found on PATH (install via `brew install whisper-cpp` or switch STT model to macOS On-Device Apple Speech)";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_LOCAL_NEURAL_TTS_MISSING: &str = "local neural TTS weights are installed, but neither `kokoro-tts` nor `piper` was found on PATH (switch TTS model to macOS Built-in TTS for instant offline playback)";

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
pub(crate) const ERR_VOICE_UNSUPPORTED_OS_TTS: &str =
    "built-in offline OS TTS is currently implemented for macOS (`say`)";

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
pub(crate) const ERR_VOICE_UNSUPPORTED_OS_STT: &str =
    "built-in offline OS STT is currently implemented for macOS (`Speech.framework`)";
