use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use url::Url;

const LITERT_LM_URL: &str = "https://github.com/google-ai-edge/LiteRT-LM/releases/download/v0.20.1/litert_lm_c_api-1.1.0.zip";
const SHADER_COMPILER_URL: &str = "https://github.com/microsoft/DirectXShaderCompiler/releases/download/v1.10.2611/dxc_2026_11_26.zip";

fn get_file_name_from_url(url: &str) -> String {
    let url = Url::parse(url).expect("Invalid url");
    let path = url
        .path_segments()
        .expect("Missing path")
        .next_back()
        .expect("Missing file name");

    path.to_string()
}

fn download_zip(url: &str, out_dir: &Path) -> PathBuf {
    let zip_file_name = get_file_name_from_url(url);
    let zip_path = out_dir.join(zip_file_name);

    if !zip_path
        .try_exists()
        .expect("Failed to check if zip path exists")
    {
        let mut reader = ureq::get(url)
            .call()
            .expect("Failed to make request")
            .into_body()
            .into_reader();

        let temp_zip_path = zip_path.with_added_extension("temp");
        let mut file = File::create(&temp_zip_path).expect("Failed to open temp zip file");
        std::io::copy(&mut reader, &mut file).expect("Failed to copy");
        file.flush().expect("Failed to flush");
        file.sync_all().expect("Failed to sync all");

        std::fs::rename(&temp_zip_path, &zip_path).expect("Failed to rename");

        drop(file);
    }

    zip_path
}

fn unzip(zip_path: &Path) -> PathBuf {
    let unzipped_path = zip_path.with_extension("");
    if !unzipped_path
        .try_exists()
        .expect("Failed to check if unzipped path exists")
    {
        let temp_unzipped_path = unzipped_path.with_added_extension("temp");

        let mut file = File::open(zip_path).expect("Failed to open zip file");
        {
            let mut zip = zip::ZipArchive::new(&mut file).expect("Failed to reat zip file");
            zip.extract(&temp_unzipped_path).expect("Failed to extract");
        }
        drop(file);

        std::fs::rename(&temp_unzipped_path, &unzipped_path)
            .expect("Failed to rename temp unzipped path");
    }

    unzipped_path
}

fn main() {
    let out_dir = std::env::var_os("OUT_DIR").expect("Missing OUT_DIR");
    let out_dir = PathBuf::from(out_dir);

    let target_os = std::env::var_os("CARGO_CFG_TARGET_OS").expect("Missing CARGO_CFG_TARGET_OS");

    let target_arch = std::env::var_os("CARGO_CFG_TARGET_ARCH")
        .expect("Missing CARGO_CFG_TARGET_ARCH")
        .into_string()
        .expect("CARGO_CFG_TARGET_ARCH is not unicode");

    let zip_path = download_zip(LITERT_LM_URL, &out_dir);
    let unzipped_path = unzip(&zip_path);

    let target = std::env::var("TARGET").expect("Missing TARGET");
    let lib_path = unzipped_path.join("lib");
    let dll_path = match target.as_str() {
        "x86_64-pc-windows-msvc" => {
            let windows_folder = lib_path.join("windows_x86_64");
            let lib_dir = windows_folder.join("lib");
            let dll_path = windows_folder.join("bin").join("litert-lm.dll");

            println!("cargo::rustc-link-search={}", lib_dir.display());

            dll_path
        }
        "aarch64-unknown-linux-gnu" => {
            let dir = lib_path.join("linux_arm64");
            let dll_path = dir.join("liblitert-lm.so");

            println!("cargo::rustc-link-search=native={}", dir.display());

            dll_path
        }
        "x86_64-unknown-linux-gnu" => {
            let dir = lib_path.join("linux_x86_64");
            let dll_path = dir.join("liblitert-lm.so");

            println!("cargo::rustc-link-search=native={}", dir.display());

            dll_path
        }
        _ => panic!("Unsupported target \"{target}\""),
    };

    println!("cargo::rustc-link-lib=litert-lm");

    let dll_name = dll_path.file_name().expect("Missing file name");
    let target_dir = out_dir
        .ancestors()
        .find(|path| path.file_name().is_some_and(|name| name == "build"))
        .and_then(|build_path| build_path.parent())
        .expect("Failed to find target profile directory");
    let out_dll_path = target_dir.join(dll_name);

    if !out_dll_path
        .try_exists()
        .expect("Failed to check if dll path exists")
    {
        #[expect(clippy::collapsible_if)]
        if let Err(error) = std::fs::copy(&dll_path, &out_dll_path) {
            panic!(
                "Failed to copy dll from \"{}\" to \"{}\": {}",
                dll_path.display(),
                out_dll_path.display(),
                error
            );
        }
    }
    println!("cargo::rerun-if-changed={}", out_dll_path.display());

    if target_os == "windows" {
        let zip_path = download_zip(SHADER_COMPILER_URL, &out_dir);
        let unzipped_path = unzip(&zip_path);

        let mut dll_path = unzipped_path.join("bin");
        let arch = match target_arch.as_str() {
            "x86" => "x86",
            "x86_64" => "x64",
            "aarch64" => "arm64",
            _ => panic!("Unsupported arch \"{target_arch}\""),
        };
        dll_path = dll_path.join(arch);
        dll_path = dll_path.join("dxcompiler.dll");

        let dll_name = dll_path.file_name().expect("Missing file name");
        let out_dll_path = target_dir.join(dll_name);

        if !out_dll_path
            .try_exists()
            .expect("Failed to check if dll path exists")
        {
            #[expect(clippy::collapsible_if)]
            if let Err(error) = std::fs::copy(&dll_path, &out_dll_path) {
                panic!(
                    "Failed to copy dll from \"{}\" to \"{}\": {}",
                    dll_path.display(),
                    out_dll_path.display(),
                    error
                );
            }
        }
        println!("cargo::rerun-if-changed={}", out_dll_path.display());
    }
}
