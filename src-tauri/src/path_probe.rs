//! 批量路径状态探测。
//!
//! 行映射（`row_to_*`）必须是纯数据库读取：文件系统访问（`is_dir`）统一由调用方
//! 通过本模块按**去重后的路径**一次探测，再回填到结果记录，避免在逐行映射时
//! 对同一路径重复 stat。

use std::collections::HashMap;
use std::path::Path;

/// 批量判定一组路径是否为现存目录：同一路径只访问一次文件系统。
///
/// 返回 `路径 → 是否为目录`；未出现的路径视为 `false`（调用方用 `get(..).copied().unwrap_or(false)`）。
pub(crate) fn existing_dirs<'a, I>(paths: I) -> HashMap<String, bool>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut map: HashMap<String, bool> = HashMap::new();
    for path in paths {
        if map.contains_key(path) {
            continue;
        }
        map.insert(path.to_string(), Path::new(path).is_dir());
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups_paths_and_handles_missing() {
        let dir = tempfile::tempdir().unwrap();
        let dir_text = dir.path().to_string_lossy().into_owned();
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").unwrap();
        let file_text = file.to_string_lossy().into_owned();
        let missing = dir.path().join("missing").to_string_lossy().into_owned();

        let probe = existing_dirs([
            dir_text.as_str(),
            dir_text.as_str(),
            file_text.as_str(),
            missing.as_str(),
        ]);
        assert_eq!(probe.len(), 3, "重复路径只探测一次");
        assert_eq!(probe.get(&dir_text), Some(&true));
        assert_eq!(probe.get(&file_text), Some(&false), "文件不是目录");
        assert_eq!(probe.get(&missing), Some(&false));
    }
}
