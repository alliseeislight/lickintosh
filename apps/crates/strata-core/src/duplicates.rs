use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const CHUNK: u64 = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub size: u64,
    pub paths: Vec<PathBuf>,
}

impl DuplicateGroup {
    pub fn reclaimable(&self) -> u64 {
        self.size.saturating_mul(self.paths.len().saturating_sub(1) as u64)
    }
}

pub fn candidates(root: &Path, min_size: u64, cancelled: &AtomicBool) -> Vec<Vec<(PathBuf, u64)>> {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancelled.load(Ordering::Relaxed) {
            return Vec::new();
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(entry.path());
            } else if meta.is_file() && meta.len() >= min_size {
                by_size.entry(meta.len()).or_default().push(entry.path());
            }
        }
    }
    by_size
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|(size, paths)| paths.into_iter().map(|p| (p, size)).collect())
        .collect()
}

pub fn find(candidates: &[Vec<(PathBuf, u64)>], mut progress: impl FnMut(usize, usize), cancelled: &AtomicBool) -> Vec<DuplicateGroup> {
    let stop = || cancelled.load(Ordering::Relaxed);
    let mut groups = Vec::new();
    let total = candidates.len();
    for (index, group) in candidates.iter().enumerate() {
        if stop() {
            return Vec::new();
        }
        progress(index, total);
        let Some(&(_, size)) = group.first() else { continue };
        if group.len() < 2 {
            continue;
        }
        let mut inodes = HashSet::new();
        let mut by_quick: HashMap<[u8; 32], Vec<PathBuf>> = HashMap::new();
        for (path, _) in group {
            if stop() {
                return Vec::new();
            }
            let Ok(meta) = std::fs::symlink_metadata(path) else { continue };
            if !meta.is_file() || meta.len() != size || !inodes.insert((meta.dev(), meta.ino())) {
                continue;
            }
            if let Some(hash) = quick_hash(path, size) {
                by_quick.entry(hash).or_default().push(path.clone());
            }
        }
        for mut paths in by_quick.into_values().filter(|p| p.len() > 1) {
            if size <= 2 * CHUNK {
                paths.sort();
                groups.push(DuplicateGroup { size, paths });
                continue;
            }
            let mut by_full: HashMap<[u8; 32], Vec<PathBuf>> = HashMap::new();
            for path in paths {
                if stop() {
                    return Vec::new();
                }
                if let Some(hash) = full_hash(&path, size, cancelled) {
                    by_full.entry(hash).or_default().push(path);
                }
            }
            for mut same in by_full.into_values().filter(|p| p.len() > 1) {
                same.sort();
                groups.push(DuplicateGroup { size, paths: same });
            }
        }
    }
    if stop() {
        return Vec::new();
    }
    progress(total, total);
    groups.sort_by(|a, b| b.reclaimable().cmp(&a.reclaimable()).then_with(|| a.paths.cmp(&b.paths)));
    groups
}

fn open_regular(path: &Path, expected: u64) -> Option<File> {
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.len() == expected).then_some(file)
}

fn quick_hash(path: &Path, size: u64) -> Option<[u8; 32]> {
    let mut file = open_regular(path, size)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; size.min(CHUNK) as usize];
    file.read_exact(&mut buffer).ok()?;
    hasher.update(&buffer);
    if size > CHUNK {
        file.seek(SeekFrom::Start(size - CHUNK)).ok()?;
        file.read_exact(&mut buffer).ok()?;
        hasher.update(&buffer);
    }
    Some(hasher.finalize().into())
}

fn full_hash(path: &Path, expected: u64, cancelled: &AtomicBool) -> Option<[u8; 32]> {
    let mut file = open_regular(path, expected)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        if cancelled.load(Ordering::Relaxed) {
            return None;
        }
        let read = file.read(&mut buffer).ok()?;
        if read == 0 {
            break;
        }
        total += read as u64;
        if total > expected {
            return None;
        }
        hasher.update(&buffer[..read]);
    }
    (total == expected).then(|| hasher.finalize().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("strata-core-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn scan(dir: &Path) -> Vec<DuplicateGroup> {
        let cancel = AtomicBool::new(false);
        find(&candidates(dir, 1, &cancel), |_, _| {}, &cancel)
    }

    #[test]
    fn groups_identical_files_and_ignores_hard_links() {
        let d = scratch("dup");
        std::fs::write(d.join("a"), "same").unwrap();
        std::fs::write(d.join("b"), "same").unwrap();
        std::fs::write(d.join("c"), "diff").unwrap();
        std::fs::hard_link(d.join("a"), d.join("link")).unwrap();
        let groups = scan(&d);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].paths.len(), 2);
        assert_eq!(groups[0].reclaimable(), 4);
    }

    #[test]
    fn full_hash_separates_files_differing_only_in_the_middle() {
        let d = scratch("middle");
        let mut a = vec![0u8; 300 * 1024];
        std::fs::write(d.join("a"), &a).unwrap();
        a[150 * 1024] = 1;
        std::fs::write(d.join("b"), &a).unwrap();
        assert!(scan(&d).is_empty());
        std::fs::write(d.join("c"), &a).unwrap();
        assert_eq!(scan(&d)[0].paths, vec![d.join("b"), d.join("c")]);
    }

    #[test]
    fn cancellation_returns_nothing() {
        let d = scratch("cancel");
        let cancel = AtomicBool::new(true);
        assert!(candidates(&d, 1, &cancel).is_empty());
    }
}
