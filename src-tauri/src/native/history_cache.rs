//! 历史会话枚举的进程内短缓存。
//!
//! 仅缓存**成功且来源可用**的 `HistoryListing`，键由 `(tool_id, 规范化工作目录)` 构成，
//! 条目附带来源目录的 mtime 戳与 30 秒 TTL；只存内存，不落库，不缓存失败 / 不可读 /
//! 来源缺失的结果。命中失败（mtime 变化或 TTL 过期）时由调用方重新枚举。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::common;
use super::history::{HistoryListing, HistoryQueryState};

/// 缓存有效期。
const TTL: Duration = Duration::from_secs(30);

struct CacheEntry {
    stamp: String,
    stored_at: Instant,
    listing: HistoryListing,
}

type CacheKey = (String, String);

fn table() -> &'static Mutex<HashMap<CacheKey, CacheEntry>> {
    static CACHE: OnceLock<Mutex<HashMap<CacheKey, CacheEntry>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn key_for(tool_id: &str, working_dir: &Path) -> CacheKey {
    (
        tool_id.to_string(),
        common::normalize_path(&working_dir.to_string_lossy()),
    )
}

/// 需要观察 mtime 的来源目录（当前仅覆盖按目录扫描历史的工具）。
fn watch_dirs(tool_id: &str, working_dir: &Path) -> Vec<PathBuf> {
    match tool_id {
        "claude-code" => {
            let encoded = super::claude::encode_dir_name(&working_dir.to_string_lossy());
            let Ok(roots) = super::claude::config_roots() else {
                return Vec::new();
            };
            roots
                .into_iter()
                .filter(|root| root.is_dir())
                .map(|root| {
                    let candidate = root.join(&encoded);
                    if candidate.is_dir() {
                        candidate
                    } else {
                        root
                    }
                })
                .collect()
        }
        "cursor" => {
            let Some(home) = common::user_home() else {
                return Vec::new();
            };
            let root = home.join(".cursor").join("projects");
            if !root.is_dir() {
                return Vec::new();
            }
            let candidate =
                root.join(common::encode_dir_name(&working_dir.to_string_lossy()));
            vec![if candidate.is_dir() { candidate } else { root }]
        }
        "trae" => {
            let Some(home) = common::user_home() else {
                return Vec::new();
            };
            let root = home.join(".trae-cn").join("memory").join("projects");
            if !root.is_dir() {
                return Vec::new();
            }
            vec![root]
        }
        _ => Vec::new(),
    }
}

/// 来源目录的 mtime 戳集合；无可观察目录时返回 `None`（跳过缓存）。
fn stamp_for(tool_id: &str, working_dir: &Path) -> Option<String> {
    let dirs = watch_dirs(tool_id, working_dir);
    if dirs.is_empty() {
        return None;
    }
    let mut parts = Vec::with_capacity(dirs.len());
    for dir in dirs {
        let modified = std::fs::metadata(&dir)
            .and_then(|meta| meta.modified())
            .ok()?;
        let millis = modified
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_millis())
            .unwrap_or(0);
        parts.push(format!("{millis}"));
    }
    Some(parts.join(";"))
}

/// 尝试命中缓存；返回 `None` 表示未命中或已过期。
pub(crate) fn get(tool_id: &str, working_dir: &Path) -> Option<HistoryListing> {
    let stamp = stamp_for(tool_id, working_dir)?;
    let key = key_for(tool_id, working_dir);
    let guard = table()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let entry = guard.get(&key)?;
    if is_fresh(entry, &stamp) {
        Some(entry.listing.clone())
    } else {
        None
    }
}

fn is_fresh(entry: &CacheEntry, stamp: &str) -> bool {
    entry.stored_at.elapsed() <= TTL && entry.stamp == stamp
}

/// 写入缓存；仅缓存成功且来源可用的结果。
pub(crate) fn put(tool_id: &str, working_dir: &Path, listing: &HistoryListing) {
    if listing.state != HistoryQueryState::Available {
        return;
    }
    let Some(stamp) = stamp_for(tool_id, working_dir) else {
        return;
    };
    let key = key_for(tool_id, working_dir);
    let mut guard = table()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.insert(
        key,
        CacheEntry {
            stamp,
            stored_at: Instant::now(),
            listing: listing.clone(),
        },
    );
}

/// 使某工具在某项目目录下的缓存失效（例如刷新 / 同步前）。
pub(crate) fn invalidate(tool_id: &str, working_dir: &Path) {
    let key = key_for(tool_id, working_dir);
    let mut guard = table()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.remove(&key);
}

/// 清空全部缓存（例如项目移除 / 重新定位）。
pub(crate) fn clear_all() {
    let mut guard = table()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::history::HistoryListing;

    #[test]
    fn only_available_listings_are_cached_and_unknown_tools_are_not() {
        let dir = tempfile::tempdir().unwrap();
        // 未列入缓存的工具：不读不写缓存。
        put("unknown-tool", dir.path(), &HistoryListing::available(Vec::new()));
        assert!(get("unknown-tool", dir.path()).is_none());

        // 即使工具在缓存范围内，失败状态也不写入缓存：此处无真实来源目录，
        // 仅验证 put 的守卫语义不依赖目录存在。
        let unreadable = HistoryListing::unreadable();
        put("claude-code", dir.path(), &unreadable);
        assert!(get("claude-code", dir.path()).is_none());
        clear_all();
    }

    #[test]
    fn freshness_requires_matching_stamp_and_unexpired_ttl() {
        let entry = CacheEntry {
            stamp: "100".to_string(),
            stored_at: Instant::now(),
            listing: HistoryListing::available(Vec::new()),
        };
        assert!(is_fresh(&entry, "100"));
        assert!(!is_fresh(&entry, "101"), "目录 mtime 变化后应视为过期");
        let expired = CacheEntry {
            stamp: "100".to_string(),
            stored_at: Instant::now() - TTL - Duration::from_secs(1),
            listing: HistoryListing::available(Vec::new()),
        };
        assert!(!is_fresh(&expired, "100"), "超过 TTL 应视为过期");
    }
}
