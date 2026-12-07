use anyhow::Context;
use anyhow::bail;
use etcetera::AppStrategy;
use etcetera::AppStrategyArgs;
use once_cell::sync::OnceCell;
use std::path::PathBuf;
use url::Url;

pub fn read_input() -> anyhow::Result<String> {
    let mut input = String::new();

    std::io::stdin()
        .read_line(&mut input)
        .context("Failed to read stdin")?;
    if input.ends_with("\r\n") {
        input.pop();
        input.pop();
    }
    if input.ends_with("\n") {
        input.pop();
    }

    Ok(input)
}

pub fn read_input_yn() -> anyhow::Result<bool> {
    let input = read_input()?;
    match input.to_lowercase().as_str() {
        "yes" | "y" => Ok(true),
        "no" | "n" => Ok(false),
        _ => bail!("\"{input}\" is not recognized"),
    }
}

pub fn get_file_name_from_url(url: &str) -> anyhow::Result<String> {
    let url = Url::parse(url).context("Failed to parse url")?;
    let path = url
        .path_segments()
        .context("Url missing path")?
        .next_back()
        .context("Missing file name")?;
    Ok(path.to_string())
}

#[derive(Debug)]
pub struct AppPaths {
    #[expect(dead_code)]
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
}

pub fn get_app_paths() -> anyhow::Result<&'static AppPaths> {
    static APP_PATHS: OnceCell<AppPaths> = OnceCell::new();
    APP_PATHS.get_or_try_init(|| {
        let strategy = etcetera::choose_app_strategy(AppStrategyArgs {
            top_level_domain: "".to_string(),
            author: "".to_string(),
            app_name: env!("CARGO_PKG_NAME").to_string(),
        })
        .context("Failed to locate app directories")?;

        let data_dir = strategy.data_dir();
        std::fs::create_dir_all(&data_dir).context("Failed to create data dir")?;

        let cache_dir = strategy.cache_dir();
        std::fs::create_dir_all(&cache_dir).context("Failed to create cache dir")?;

        anyhow::Ok(AppPaths {
            data_dir,
            cache_dir,
        })
    })
}
