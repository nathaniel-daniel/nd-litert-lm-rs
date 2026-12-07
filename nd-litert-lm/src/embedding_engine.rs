use crate::Backend;
use crate::Error;
use crate::InputData;
use crate::LiteRtLmStatusCode;
use nd_litert_lm_sys::LiteRtLmEmbeddingEngine;
use nd_litert_lm_sys::LiteRtLmEmbeddingEngineSettings;
use nd_litert_lm_sys::LiteRtLmEmbeddingOptions;
use nd_litert_lm_sys::LiteRtLmEmbeddingResponse;
use nd_litert_lm_sys::LiteRtLmInputData;
use nd_litert_lm_sys::litert_lm_embedding_engine_compute_embedding;
use nd_litert_lm_sys::litert_lm_embedding_engine_create;
use nd_litert_lm_sys::litert_lm_embedding_engine_delete;
use nd_litert_lm_sys::litert_lm_embedding_engine_settings_create;
use nd_litert_lm_sys::litert_lm_embedding_engine_settings_delete;
use nd_litert_lm_sys::litert_lm_embedding_options_create;
use nd_litert_lm_sys::litert_lm_embedding_options_delete;
use nd_litert_lm_sys::litert_lm_embedding_response_delete;
use nd_litert_lm_sys::litert_lm_embedding_response_get_size;
use nd_litert_lm_sys::litert_lm_embedding_response_get_values;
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
pub struct EmbeddingResponse {
    ptr: *mut LiteRtLmEmbeddingResponse,
}

impl EmbeddingResponse {
    pub fn get_size(&self) -> Result<usize, Error> {
        let mut size: MaybeUninit<usize> = MaybeUninit::zeroed();
        let code = unsafe { litert_lm_embedding_response_get_size(self.ptr, size.as_mut_ptr()) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let size = unsafe { size.assume_init() };
        Ok(size)
    }

    fn get_values(&self) -> Result<*const f32, Error> {
        let mut values: MaybeUninit<*const f32> = MaybeUninit::zeroed();
        let code =
            unsafe { litert_lm_embedding_response_get_values(self.ptr, values.as_mut_ptr()) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let values = unsafe { values.assume_init() };
        Ok(values)
    }

    pub fn get_slice(&self) -> Result<&[f32], Error> {
        let size = self.get_size()?;
        if size == 0 {
            return Ok(&[]);
        }
        let values = self.get_values()?;
        assert!(!values.is_null());
        let slice = unsafe { std::slice::from_raw_parts(values, size) };
        Ok(slice)
    }
}

impl Drop for EmbeddingResponse {
    fn drop(&mut self) {
        unsafe { litert_lm_embedding_response_delete(self.ptr) }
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

    pub fn compute_embedding(
        &self,
        inputs: &[InputData],
        options: &EmbeddingOptions,
    ) -> Result<EmbeddingResponse, Error> {
        let mut response: MaybeUninit<*mut LiteRtLmEmbeddingResponse> = MaybeUninit::zeroed();
        let code = unsafe {
            litert_lm_embedding_engine_compute_embedding(
                self.ptr,
                inputs.as_ptr().cast::<*const LiteRtLmInputData>(),
                inputs.len(),
                options.ptr,
                response.as_mut_ptr(),
            )
        };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let ptr = unsafe { response.assume_init() };

        Ok(EmbeddingResponse { ptr })
    }
}

impl Drop for EmbeddingEngine {
    fn drop(&mut self) {
        unsafe { litert_lm_embedding_engine_delete(self.ptr) }
    }
}
