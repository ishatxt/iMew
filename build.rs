fn main() {
    // Re-run only if embedded icon assets change (self-contained at the repository root)
    println!("cargo:rerun-if-changed=assets/imew-logo.ico");
    println!("cargo:rerun-if-changed=assets/imew-logo.png");

    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-env=IMEW_PLATFORM=windows");
    }
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-env=IMEW_PLATFORM=macos");
    }
    #[cfg(target_os = "linux")]
    {
        println!("cargo:rustc-env=IMEW_PLATFORM=linux");
    }
}
