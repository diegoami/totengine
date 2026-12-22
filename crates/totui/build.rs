//! Stamps the browser page with the short commit hash (#291). Without git, or
//! when this source is not tracked by the surrounding repository, it says
//! "unknown". No test or golden reads the value itself.
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    (out.status.success()).then(|| text.trim().to_string())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let tracked = git(&["ls-files", "--error-unmatch", "Cargo.toml"]).is_some();
    let sha = tracked
        .then(|| git(&["rev-parse", "--short", "HEAD"]))
        .flatten();
    if sha.is_some() {
        // The HEAD log grows on every commit, checkout and reset.
        for name in ["HEAD", "logs/HEAD"] {
            if let Some(path) = git(&["rev-parse", "--git-path", name]) {
                if std::path::Path::new(&path).exists() {
                    println!("cargo:rerun-if-changed={path}");
                }
            }
        }
    }
    println!(
        "cargo:rustc-env=TOTENGINE_BUILD={}",
        sha.as_deref().unwrap_or("unknown")
    );
}
