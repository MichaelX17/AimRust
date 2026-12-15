use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/aim-rust.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };

    let ico_path = Path::new(&manifest_dir).join("assets").join("aim-rust.ico");
    if !ico_path.is_file() {
        println!(
            "cargo:warning=Windows icon missing at {}; skipping resource embedding",
            ico_path.display()
        );
        return;
    }

    let out_path = PathBuf::from(&out_dir);
    let rc_path = out_path.join("aimrust.rc");
    let res_path = out_path.join("aimrust.res");

    let ico_escaped = ico_path.to_string_lossy().replace('\\', "/");
    let rc_contents = format!("1 ICON \"{ico_escaped}\"\n");
    if let Err(err) = fs::write(&rc_path, rc_contents) {
        println!("cargo:warning=Failed to write {}: {err}", rc_path.display());
        return;
    }

    let compiled = compile_resource(&rc_path, &res_path);
    if compiled {
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    } else {
        println!(
            "cargo:warning=No Windows resource compiler (rc.exe / llvm-rc / windres) found; executable icon will not be embedded"
        );
    }
}

fn compile_resource(rc_path: &Path, res_path: &Path) -> bool {
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        for windres in ["x86_64-w64-mingw32-windres", "windres"] {
            if run_cmd(
                Path::new(windres),
                &[
                    "-O",
                    "coff",
                    "-i",
                    &rc_path.to_string_lossy(),
                    "-o",
                    &res_path.to_string_lossy(),
                ],
            ) {
                return true;
            }
        }
    }

    if let Some(rc_exe) = find_msvc_rc()
        && run_cmd(
            &rc_exe,
            &[
                "/nologo",
                "/fo",
                &res_path.to_string_lossy(),
                &rc_path.to_string_lossy(),
            ],
        )
    {
        return true;
    }

    run_cmd(
        Path::new("llvm-rc"),
        &[
            "/fo",
            &res_path.to_string_lossy(),
            &rc_path.to_string_lossy(),
        ],
    )
}

fn run_cmd(program: &Path, args: &[&str]) -> bool {
    match Command::new(program).args(args).output() {
        Ok(output) if output.status.success() => true,
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.trim().is_empty() {
                println!(
                    "cargo:warning={} failed: {}",
                    program.display(),
                    stderr.trim()
                );
            }
            false
        }
        Err(_) => false,
    }
}

fn find_msvc_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }

    let arch_dir = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => "x86",
        Ok("aarch64") => "arm64",
        _ => "x64",
    };

    for root_var in ["ProgramFiles(x86)", "ProgramFiles"] {
        let Ok(root) = env::var(root_var) else {
            continue;
        };
        let bin_dir = PathBuf::from(root)
            .join("Windows Kits")
            .join("10")
            .join("bin");
        let Ok(entries) = fs::read_dir(&bin_dir) else {
            continue;
        };

        let mut versions: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();

        for ver_dir in versions {
            let candidate = ver_dir.join(arch_dir).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}
