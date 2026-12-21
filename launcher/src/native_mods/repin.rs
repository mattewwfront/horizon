//! Moves installed native mods to a game revision. The launcher compiles the mods' own source,
//! so pinning each package to the game build lets the same source build against the newer game.
use super::{installed_files, is_revision, NATIVE_MANIFEST};
use crate::browser::installed::Installed;
use horizon_platform::mod_package::index::native::Bundle;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::Path;

/// Rewrites `horizon-mod.toml` text so `[native] horizon` is `revision`.
fn repin_manifest(text: &str, revision: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut in_native = false;
    let mut replaced = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') && !trimmed.starts_with("[[") {
            in_native = trimmed.trim() == "[native]";
        }
        if in_native && !replaced {
            if let Some(eq) = line.find('=') {
                if line[..eq].trim() == "horizon" {
                    let indent = &line[..line.len() - trimmed.len()];
                    let newline = if line.ends_with("\r\n") {
                        "\r\n"
                    } else if line.ends_with('\n') {
                        "\n"
                    } else {
                        ""
                    };
                    out.push_str(indent);
                    out.push_str(&format!("horizon = \"{revision}\"{newline}"));
                    replaced = true;
                    continue;
                }
            }
        }
        out.push_str(line);
    }
    if !replaced {
        return Err(format!(
            "{NATIVE_MANIFEST} has no [native] horizon line to update."
        ));
    }
    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// Pins every installed native `.hmod` in `home` to `revision` and updates the browser's
/// recorded checksum for each file it rewrites. Returns how many mods changed.
pub fn repin_installed(home: &Path, revision: &str) -> Result<usize, String> {
    if !is_revision(revision) {
        return Err(format!("{revision} is not a Horizon commit (40 hex digits)."));
    }
    let files = installed_files(home)?;
    let mut installed = Installed::load(home)?;
    let mut changed = 0;
    for path in files {
        if crate::native_status::legacy_format(&path) {
            continue;
        }
        let mut bundle = match Bundle::read(&path) {
            Ok(bundle) => bundle,
            Err(_) => continue,
        };
        let Some(native) = bundle.manifest.native.as_ref() else {
            continue;
        };
        if native.horizon == revision {
            continue;
        }
        let text = bundle
            .files
            .get(NATIVE_MANIFEST)
            .ok_or_else(|| format!("{}: {NATIVE_MANIFEST} is missing", path.display()))
            .and_then(|bytes| {
                String::from_utf8(bytes.clone())
                    .map_err(|_| format!("{}: {NATIVE_MANIFEST} isn't text", path.display()))
            })
            .and_then(|text| repin_manifest(&text, revision))?;
        bundle
            .files
            .insert(NATIVE_MANIFEST.to_owned(), text.into_bytes());
        let temporary = path.with_file_name(format!(
            ".{}.repin-{}",
            path.file_name().unwrap_or_default().to_string_lossy(),
            std::process::id()
        ));
        let write = || -> Result<(), String> {
            let file = fs::File::create(&temporary).map_err(|e| e.to_string())?;
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for (name, bytes) in &bundle.files {
                zip.start_file(name.as_str(), options)
                    .map_err(|e| e.to_string())?;
                zip.write_all(bytes).map_err(|e| e.to_string())?;
            }
            let file = zip.finish().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            drop(file);
            fs::rename(&temporary, &path).map_err(|e| e.to_string())
        };
        if let Err(error) = write() {
            let _ = fs::remove_file(&temporary);
            return Err(format!("{}: {error}", path.display()));
        }
        let digest = sha256_hex(&fs::read(&path).map_err(|e| e.to_string())?);
        if let Ok(relative) = path.strip_prefix(home) {
            let relative = relative.to_string_lossy().replace('\\', "/");
            for entry in installed.entries.iter_mut().filter(|e| e.file == relative) {
                entry.checksum = format!("SHA-256:{digest}");
            }
        }
        changed += 1;
    }
    if changed > 0 {
        installed.save(home)?;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "dd67b76ff23e28c6d8e21859df600d31572f81a0";
    const B: &str = "3ca221e762b8a0d0e66143e468a01e5409f167ad";

    #[test]
    fn a_native_manifest_moves_only_its_horizon_pin() {
        let text = format!(
            "id = 'example'\nversion = '0.1.0'\n[native]\ngame = '26.3'\nhorizon = '{A}'\nmixins = '{A}'\n"
        );
        let moved = repin_manifest(&text, B).unwrap();
        assert!(moved.contains(&format!("horizon = \"{B}\"")), "{moved}");
        assert!(moved.contains(&format!("mixins = '{A}'")), "{moved}");
        assert!(!moved.contains(&format!("horizon = \"{A}\"")), "{moved}");
    }

    #[test]
    fn a_manifest_without_a_native_pin_is_refused() {
        assert!(repin_manifest("id = 'example'\n", B).is_err());
    }
}
