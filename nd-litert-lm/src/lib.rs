mod conversation;
mod embedding_engine;
mod engine;
mod error;
mod version;

pub use self::conversation::Conversation;
pub use self::conversation::ConversationConfig;
pub use self::conversation::ConversationMessage;
pub use self::conversation::ConversationMessageContent;
pub use self::conversation::ConversationMessageRole;
pub use self::conversation::ConversationOptionalArgs;
pub use self::conversation::FunctionParameters as ConversationFunctionParameters;
pub use self::conversation::ThinkingConfig;
pub use self::conversation::Tool as ConversationTool;
pub use self::conversation::ToolProperty as ConversationToolProperty;
pub use self::embedding_engine::EmbeddingEngine;
pub use self::embedding_engine::EmbeddingEngineSettings;
pub use self::embedding_engine::EmbeddingOptions;
pub use self::embedding_engine::EmbeddingResponse;
pub use self::engine::Engine;
pub use self::engine::EngineSettings;
pub use self::engine::InputData;
pub use self::error::Error;
pub use self::version::get_api_version;
use nd_litert_lm_sys::LiteRtLmLogSeverity;
use nd_litert_lm_sys::LiteRtLmStatusCode;
use nd_litert_lm_sys::litert_lm_set_min_log_level;
pub use serde_json::Value;
use std::ffi::CStr;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum LogSeverity {
    Verbose,
    Debug,
    Info,
    Warning,
    Error,
    Fatal,
    Silent,
}

impl LogSeverity {
    /// Get the -sys rep of this enum.
    fn as_raw(self) -> LiteRtLmLogSeverity {
        match self {
            Self::Verbose => LiteRtLmLogSeverity::kLiteRtLmLogSeverityVerbose,
            Self::Debug => LiteRtLmLogSeverity::kLiteRtLmLogSeverityDebug,
            Self::Info => LiteRtLmLogSeverity::kLiteRtLmLogSeverityInfo,
            Self::Warning => LiteRtLmLogSeverity::kLiteRtLmLogSeverityWarning,
            Self::Error => LiteRtLmLogSeverity::kLiteRtLmLogSeverityError,
            Self::Fatal => LiteRtLmLogSeverity::kLiteRtLmLogSeverityFatal,
            Self::Silent => LiteRtLmLogSeverity::kLiteRtLmLogSeveritySilent,
        }
    }
}

/// Set the min log level.
pub fn set_min_log_level(level: LogSeverity) -> Result<(), Error> {
    let code = unsafe { litert_lm_set_min_log_level(level.as_raw()) };
    if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
        return Err(Error::last_error_clear());
    }

    Ok(())
}

/// The backend.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Backend {
    Cpu,
    Gpu,
    Npu,
}

impl Backend {
    fn as_cstr(self) -> &'static CStr {
        match self {
            Self::Cpu => c"cpu",
            Self::Gpu => c"gpu",
            Self::Npu => c"npu",
        }
    }
}
