use crate::util::get_app_paths;
use anyhow::Context;

const DEFAULT_CONFIG: &str = include_str!("default.config.toml");

#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub enum EngineBackend {
    #[serde(rename = "cpu")]
    Cpu,

    #[serde(rename = "gpu")]
    Gpu,
}

impl From<EngineBackend> for nd_litert_lm::EngineSettingsBackend {
    fn from(value: EngineBackend) -> Self {
        match value {
            EngineBackend::Cpu => nd_litert_lm::EngineSettingsBackend::Cpu,
            EngineBackend::Gpu => nd_litert_lm::EngineSettingsBackend::Gpu,
        }
    }
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct EngineConfig {
    #[serde(default)]
    pub backend: Option<EngineBackend>,

    #[serde(default, rename = "vision-backend")]
    pub vision_backend: Option<EngineBackend>,

    #[serde(default, rename = "audio-backend")]
    pub audio_backend: Option<EngineBackend>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Config {
    #[serde(default)]
    pub engine: EngineConfig,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let paths = get_app_paths()?;

        let path = paths.data_dir.join("config.toml");
        let data = match std::fs::read_to_string(&path) {
            Ok(data) => data,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let temp_path = path.with_added_extension("temp");
                std::fs::write(&temp_path, DEFAULT_CONFIG)?;
                std::fs::rename(&temp_path, path)?;

                DEFAULT_CONFIG.to_string()
            }
            Err(error) => {
                return Err(error).context("Failed to write config");
            }
        };
        let config: Self = toml::from_str(&data)?;

        Ok(config)
    }
}
