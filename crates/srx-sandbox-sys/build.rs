use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(srx_pqc_sys_linked)");
    println!("cargo:rerun-if-env-changed=SRX_PQC_SYS_LIB_DIR");

    if env::var_os("CARGO_FEATURE_PQC_COMPSIG").is_none() {
        return;
    }

    let Some(lib_dir_os) = env::var_os("SRX_PQC_SYS_LIB_DIR") else {
        return;
    };
    if lib_dir_os.is_empty() {
        return;
    }
    let lib_dir = PathBuf::from(&lib_dir_os);
    let archive_name = if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        "srx_pqc_sys.lib"
    } else {
        "libsrx_pqc_sys.a"
    };
    let archive_path = lib_dir.join(archive_name);
    if !archive_path.is_file() {
        return;
    }

    println!("cargo:rerun-if-changed={}", archive_path.display());
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=srx_pqc_sys");
    println!("cargo:rustc-cfg=srx_pqc_sys_linked");
}
