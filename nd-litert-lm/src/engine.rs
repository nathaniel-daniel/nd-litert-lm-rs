use crate::Backend;
use crate::Error;
use nd_litert_lm_sys::LiteRtLmEngine;
use nd_litert_lm_sys::LiteRtLmEngineSettings;
use nd_litert_lm_sys::LiteRtLmInputData;
use nd_litert_lm_sys::LiteRtLmInputDataType;
use nd_litert_lm_sys::LiteRtLmStatusCode;
use nd_litert_lm_sys::litert_lm_engine_create;
use nd_litert_lm_sys::litert_lm_engine_delete;
use nd_litert_lm_sys::litert_lm_engine_settings_create;
use nd_litert_lm_sys::litert_lm_engine_settings_delete;
use nd_litert_lm_sys::litert_lm_engine_settings_set_enable_speculative_decoding;
use nd_litert_lm_sys::litert_lm_engine_settings_set_max_num_tokens;
use nd_litert_lm_sys::litert_lm_engine_settings_set_num_threads;
use nd_litert_lm_sys::litert_lm_input_data_create;
use nd_litert_lm_sys::litert_lm_input_data_delete;
use std::ffi::CString;
use std::mem::MaybeUninit;
use std::os::raw::c_void;
use std::path::Path;

#[derive(Debug)]
#[repr(transparent)]
pub struct InputData {
    ptr: *mut LiteRtLmInputData,
}

impl InputData {
    fn new(data_type: LiteRtLmInputDataType, data: &[u8]) -> Result<Self, Error> {
        let mut input_data: MaybeUninit<*mut LiteRtLmInputData> = MaybeUninit::zeroed();
        let code = unsafe {
            litert_lm_input_data_create(
                data_type,
                data.as_ptr().cast::<c_void>(),
                data.len(),
                input_data.as_mut_ptr(),
            )
        };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let ptr = unsafe { input_data.assume_init() };

        Ok(Self { ptr })
    }

    pub fn new_text(text: &str) -> Result<Self, Error> {
        Self::new(
            LiteRtLmInputDataType::kLiteRtLmInputDataTypeText,
            text.as_bytes(),
        )
    }

    pub fn new_image(image: &[u8]) -> Result<Self, Error> {
        Self::new(LiteRtLmInputDataType::kLiteRtLmInputDataTypeImage, image)
    }
}

impl Drop for InputData {
    fn drop(&mut self) {
        unsafe { litert_lm_input_data_delete(self.ptr) }
    }
}

#[derive(Debug)]
pub struct EngineSettings {
    ptr: *mut LiteRtLmEngineSettings,
}

impl EngineSettings {
    /// Create new engine settings.
    ///
    /// # Returns
    /// Returns new engine settings is successful.
    /// Returns an error on failure.
    /// Returns an error if the model path is not utf8.
    ///
    /// # Panics
    /// Panics if `model_path` has an interior NUL.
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
        let mut settings: MaybeUninit<*mut LiteRtLmEngineSettings> = MaybeUninit::zeroed();
        let code = unsafe {
            litert_lm_engine_settings_create(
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

    /// Set the max tokens for an engine.
    pub fn set_max_num_tokens(&self, max_num_tokens: u32) -> Result<(), Error> {
        let max_num_tokens = i32::try_from(max_num_tokens)
            .map_err(|error| Error::custom_with_error("max_num_tokens is too large", error))?;

        let code =
            unsafe { litert_lm_engine_settings_set_max_num_tokens(self.ptr, max_num_tokens) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }

        Ok(())
    }

    /// Set the number of cpu threads.
    pub fn set_num_threads(&self, num_threads: u32) -> Result<(), Error> {
        let num_threads = i32::try_from(num_threads)
            .map_err(|error| Error::custom_with_error("num_threads must be positive", error))?;
        let code = unsafe { litert_lm_engine_settings_set_num_threads(self.ptr, num_threads) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }

        Ok(())
    }

    /// Set whether speculative decoding is enabled.
    pub fn set_enable_speculative_decoding(
        &self,
        enable_speculative_decoding: bool,
    ) -> Result<(), Error> {
        let code = unsafe {
            litert_lm_engine_settings_set_enable_speculative_decoding(
                self.ptr,
                enable_speculative_decoding,
            )
        };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }

        Ok(())
    }
}

impl Drop for EngineSettings {
    fn drop(&mut self) {
        unsafe {
            litert_lm_engine_settings_delete(self.ptr);
        }
    }
}

#[derive(Debug)]
pub struct Engine {
    ptr: *mut LiteRtLmEngine,
}

impl Engine {
    /// Create a new `Engine`.
    pub fn new(settings: &EngineSettings) -> Result<Self, Error> {
        let mut engine: MaybeUninit<*mut LiteRtLmEngine> = MaybeUninit::zeroed();
        let code = unsafe { litert_lm_engine_create(settings.ptr, engine.as_mut_ptr()) };
        if code != LiteRtLmStatusCode::kLiteRtLmStatusOk {
            return Err(Error::last_error_clear());
        }
        let ptr = unsafe { engine.assume_init() };
        Ok(Self { ptr })
    }

    /// Get the engine ptr.
    pub fn as_ptr(&self) -> *mut LiteRtLmEngine {
        self.ptr
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe { litert_lm_engine_delete(self.ptr) }
    }
}
