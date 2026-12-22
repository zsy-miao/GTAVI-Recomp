use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=VODKA_BUILD_ID");
    let build_id = env::var("VODKA_BUILD_ID")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "dev".to_owned());
    println!("cargo:rustc-env=VODKA_BUILD_ID={build_id}");

    println!("cargo:rerun-if-changed=../launcher/src-tauri/icons/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../launcher/src-tauri/icons/icon.ico");
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource icon embedding failed: {err}");
        }
    }
}
