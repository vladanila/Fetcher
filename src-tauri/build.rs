fn main() {
    #[cfg(windows)]
    windows_gnu_short_paths();

    #[cfg(not(windows))]
    tauri_build::build();
}

#[cfg(windows)]
fn windows_gnu_short_paths() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "gnu" {
        tauri_build::build();
        return;
    }

    // GNU `windres` invokes `gcc -E` via `popen` without quoting `-I` or input paths,
    // which breaks whenever `OUT_DIR` contains spaces (e.g. Windows user/repo paths).
    if let Some(out_dir) = std::env::var_os("OUT_DIR") {
        let out_path = std::path::Path::new(&out_dir);
        if out_path.to_string_lossy().contains(' ') {
            if let Some(short_out) = to_short_path(out_path) {
                std::env::set_var("OUT_DIR", &short_out);
            }
        }
    }

    let mut windows_attrs = tauri_build::WindowsAttributes::new();
    let default_icon = std::path::PathBuf::from("icons/icon.ico");
    if let Ok(abs_icon) = std::fs::canonicalize(&default_icon) {
        if let Some(short_icon) = to_short_path(&abs_icon) {
            windows_attrs = windows_attrs.window_icon_path(short_icon);
        }
    }

    let attrs = tauri_build::Attributes::new().windows_attributes(windows_attrs);
    if let Err(err) = tauri_build::try_build(attrs) {
        panic!("error while running tauri-build: {err:#}");
    }
}

#[cfg(windows)]
fn to_short_path(path: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    #[link(name = "kernel32")]
    extern "system" {
        fn GetShortPathNameW(
            lpszLongPath: *const u16,
            lpszShortPath: *mut u16,
            cchBuffer: u32,
        ) -> u32;
    }

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: `wide` is NUL-terminated and valid for reads; null destination with 0 length queries required buffer size.
    let len = unsafe { GetShortPathNameW(wide.as_ptr(), std::ptr::null_mut(), 0) };
    if len == 0 {
        return None;
    }

    let mut buf = vec![0u16; len as usize];
    // SAFETY: `buf` has capacity `len` UTF-16 code units, matching the `cchBuffer` argument.
    let written = unsafe { GetShortPathNameW(wide.as_ptr(), buf.as_mut_ptr(), len) };
    if written == 0 || written >= len {
        return None;
    }

    // `std::fs::canonicalize` produces a `\\?\` verbatim prefix which GNU `windres` dislikes; strip it when present.
    let decoded = std::ffi::OsString::from_wide(&buf[..written as usize]);
    let s = decoded.to_string_lossy();
    let stripped = s.strip_prefix(r"\\?\").unwrap_or(&s);
    Some(std::path::PathBuf::from(stripped))
}
