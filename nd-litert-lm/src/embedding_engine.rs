use crate::Backend;
use crate::Error;
use crate::LiteRtLmStatusCode;
use nd_litert_lm_sys::LiteRtLmEmbeddingEngine;
use nd_litert_lm_sys::LiteRtLmEmbeddingEngineSettings;
use nd_litert_lm_sys::LiteRtLmEmbeddingOptions;
use nd_litert_lm_sys::litert_lm_embedding_engine_create;
use nd_litert_lm_sys::litert_lm_embedding_engine_delete;
use nd_litert_lm_sys::litert_lm_embedding_engine_settings_create;
use nd_litert_lm_sys::litert_lm_embedding_engine_settings_delete;
use nd_litert_lm_sys::litert_lm_embedding_options_create;
use nd_litert_lm_sys::litert_lm_embedding_options_delete;
use std::ffi::CString;
use std::mem::MaybeUninit;
use std::path::Path;

#[derive(Debug)]
pub struct EmbeddingEngineSettings {
    ptr: *mut LiteRtLmEmbeddingEngineSettings,
}

impl EmbeddingEngineSettings {
    pub fn new<P>(
        model_path: P,
        backend: Backend,
        vision_backend: Option<Backend>,
        audio_backend: Option<Backend>,
    ) -> Result<Self, Error>
    where
        P: AsRef<Path>,
    {
        let model_path = model_path.as_ref();
        let model_path = model_path
            .to_str()
            .ok_or_else(|| Error::custom("model_path is not utf8"))?;
        let model_path = CString::new(model_path).expect("model_path has an interior NUL");
        let backend = backend.as_cstr();
        let vision_backend = vision_backend
            .map(|backend| backend.as_cstr().as_ptr())
            .unwrap_or(std::ptr::null());
        let audio_backend = audio_backend
            .map(|backend| backend.as_cstr().as_ptr())
            .unwrap_or(std::ptr::null());
        let mut settings: MaybeUninit<*mut LiteRtLmEmbeddingEngineSettings> = MaybeUninit::zeroed();
        let code = unsafe {
            litert_lm_embedding_engine_settings_create(
                model_path.as_ptr(),
                backend.as_ptr(),
                vision_backend,
                audio_backend,
                settings.as_mut_ptr(),
            )
        };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let ptr = unsafe { settings.assume_init() };

        Ok(Self { ptr })
    }
}

impl Drop for EmbeddingEngineSettings {
    fn drop(&mut self) {
        unsafe { litert_lm_embedding_engine_settings_delete(self.ptr) }
    }
}

#[derive(Debug)]
pub struct EmbeddingOptions {
    ptr: *mut LiteRtLmEmbeddingOptions,
}

impl EmbeddingOptions {
    pub fn new() -> Result<Self, Error> {
        let mut options: MaybeUninit<*mut LiteRtLmEmbeddingOptions> = MaybeUninit::zeroed();
        let code = unsafe { litert_lm_embedding_options_create(options.as_mut_ptr()) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let ptr = unsafe { options.assume_init() };

        Ok(Self { ptr })
    }
}

impl Drop for EmbeddingOptions {
    fn drop(&mut self) {
        unsafe {
            litert_lm_embedding_options_delete(self.ptr);
        }
    }
}

#[derive(Debug)]
pub struct EmbeddingEngine {
    ptr: *mut LiteRtLmEmbeddingEngine,
}

impl EmbeddingEngine {
    pub fn new(settings: &EmbeddingEngineSettings) -> Result<Self, Error> {
        let mut engine: MaybeUninit<*mut LiteRtLmEmbeddingEngine> = MaybeUninit::zeroed();
        let code = unsafe { litert_lm_embedding_engine_create(settings.ptr, engine.as_mut_ptr()) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let ptr = unsafe { engine.assume_init() };

        Ok(Self { ptr })
    }
}

impl Drop for EmbeddingEngine {
    fn drop(&mut self) {
        unsafe { litert_lm_embedding_engine_delete(self.ptr) }
    }
}
