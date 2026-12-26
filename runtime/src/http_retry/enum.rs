/// Expected binary container or model format validated after downloading remote assets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinaryAssetKind {
    /// Generic non-HTML binary payload.
    AnyBinary,
    /// Bzip2-compressed archive (`BZh` magic prefix).
    TarBz2,
    /// Gzip-compressed archive (`0x1F 0x8B` magic prefix).
    TarGz,
    /// Standard PKZIP archive (`PK\x03\x04` magic prefix).
    Zip,
    /// ONNX protobuf model file (non-empty binary, non-HTML, non-JSON error).
    Onnx,
    /// GGUF quantized neural model checkpoint (`GGUF` magic prefix).
    Gguf,
    /// RIFF/WAVE PCM audio file (`RIFF....WAVE` header).
    Wav,
}

/// Classification determining whether an HTTP status or transport failure should be retried.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HttpRetryDisposition {
    /// Transient transport or server/rate-limit failure safe to retry with backoff.
    Retryable,
    /// Deterministic client or validation error that must fast-fail immediately.
    NonRetryable,
}
