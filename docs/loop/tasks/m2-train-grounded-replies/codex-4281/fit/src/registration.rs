use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::Path,
};

use super::{checked_read, sha, Result, BASELINE_SHA256};

const REQUIRED: [&str; 7] = [
    "device.cu",
    "scope-margin-device-aot",
    "scope-margin-fixture",
    "scope-pairs.bin",
    "baseline.words",
    "PRE-RUN.md",
    "FIT.md",
];

fn digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) fn verify(
    config: &Path,
    expected_sha256: &str,
    packet_sha256: &str,
) -> Result<BTreeMap<String, String>> {
    if !digest(expected_sha256) {
        return Err("FIT config requires its reviewed lowercase SHA-256".into());
    }
    let bytes = checked_read(config, expected_sha256)?;
    let contents = std::str::from_utf8(&bytes)?;
    let directory = config.parent().ok_or("FIT config has no parent path")?;
    let mut required = BTreeMap::new();
    let mut paths = BTreeSet::new();
    for line in contents.lines() {
        let (hash, file) = line
            .split_once("  ")
            .ok_or("FIT config must use standard SHA-256 digest and filename lines")?;
        let path = Path::new(file);
        let basename = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("FIT config file has no usable name")?;
        if !digest(hash) || !paths.insert(file) {
            return Err("FIT config has an invalid or repeated file line".into());
        }
        checked_read(&directory.join(path), hash)?;
        if REQUIRED.contains(&basename)
            && required
                .insert(basename.to_owned(), hash.to_owned())
                .is_some()
        {
            return Err(format!("FIT config repeats required file {basename}").into());
        }
    }
    let executable = env::current_exe()?;
    let executable_sha256 = sha(&std::fs::read(executable)?);
    if !REQUIRED.iter().all(|name| required.contains_key(*name))
        || required["baseline.words"] != BASELINE_SHA256
        || required["scope-pairs.bin"] != packet_sha256
        || required["scope-margin-fixture"] != executable_sha256
    {
        return Err("FIT config lacks the reviewed source, binaries, packet or baseline".into());
    }
    Ok(required)
}
