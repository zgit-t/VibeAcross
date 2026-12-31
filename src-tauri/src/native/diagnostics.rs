//! 诊断日志。
//!
//! VibeAcross 默认只写 `warn` / `error` 级别日志；`info` / `debug` 仅在
//! `app_settings` KV `diagnostics_verbose="1"` 开启时写入（默认关闭，避免干扰用户）。
//! 日志写入固定文件（系统临时目录下的 `vibeacross-opencode.log`），通过常驻文件句柄
//! 追加；单文件达到 2 MiB 时在写入前轮转为 `vibeacross-opencode.log.1`。
//!
//! 安全约束：日志不写口令、响应正文、命令参数原文；路径中的用户名部分经
//! [`redact_path`] 脱敏为 `<user>` 或 `~`。写入失败一律忽略，绝不影响主流程。

use crate::error::{AppError, ErrorKind};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// 日志级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    fn label(self) -> &'static str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
}

/// 日志文件大小上限；写入前判断，超过则轮转为 `.1`。
const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;

/// `diagnostics_verbose="1"` 的进程内缓存；由应用启动 / 设置读取时刷新。
static VERBOSE: AtomicBool = AtomicBool::new(false);

/// 常驻文件句柄与写入互斥。
static SINK: OnceLock<Mutex<LogSink>> = OnceLock::new();

struct LogSink {
    path: PathBuf,
    file: Option<File>,
}

impl LogSink {
    fn new(path: PathBuf) -> Self {
        Self { path, file: None }
    }

    /// 写入一行（含长度前判断的轮转）；失败静默忽略。
    fn append(&mut self, line: &str, max_bytes: u64) {
        let incoming = line.len() as u64;
        let current = self
            .file
            .as_ref()
            .and_then(|file| file.metadata().ok())
            .map(|meta| meta.len())
            .or_else(|| std::fs::metadata(&self.path).ok().map(|meta| meta.len()))
            .unwrap_or(0);
        if current > 0 && current.saturating_add(incoming) > max_bytes {
            self.rotate();
        }
        if self.file.is_none() {
            self.file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
                .ok();
        }
        if let Some(file) = self.file.as_mut() {
            if file.write_all(line.as_bytes()).is_err() {
                self.file = None;
            } else {
                let _ = file.flush();
            }
        }
    }

    /// 轮转：关闭当前句柄 → `path` 重命名为 `path.1` → 下次写入重新创建。
    fn rotate(&mut self) {
        self.file = None;
        let rotated = rotated_path(&self.path);
        let _ = std::fs::remove_file(&rotated);
        let _ = std::fs::rename(&self.path, &rotated);
    }
}

fn sink() -> &'static Mutex<LogSink> {
    SINK.get_or_init(|| Mutex::new(LogSink::new(log_path())))
}

fn rotated_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".1");
    PathBuf::from(name)
}

/// 诊断日志的绝对路径：系统临时目录下的 `vibeacross-opencode.log`。
pub fn log_path() -> PathBuf {
    std::env::temp_dir().join("vibeacross-opencode.log")
}

/// 是否写入该级别：默认仅 warn / error；verbose 开启时全部写入。
pub(crate) fn should_write(level: LogLevel, verbose: bool) -> bool {
    match level {
        LogLevel::Warn | LogLevel::Error => true,
        LogLevel::Debug | LogLevel::Info => verbose,
    }
}

/// 刷新 verbose 开关（由应用启动与设置读取路径调用）。
pub fn set_verbose(enabled: bool) {
    VERBOSE.store(enabled, Ordering::Relaxed);
}

/// 当前是否开启 verbose（info / debug 日志）。
pub fn is_verbose() -> bool {
    VERBOSE.load(Ordering::Relaxed)
}

pub(crate) fn format_line(level: LogLevel, module: &str, message: &str) -> String {
    format!(
        "[{}] [{:<5}] [{}] {}\n",
        timestamp(),
        level.label(),
        module,
        message
    )
}

fn write(level: LogLevel, module: &str, message: &str) {
    if !should_write(level, is_verbose()) {
        return;
    }
    let line = format_line(level, module, message);
    let mut guard = sink()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.append(&line, MAX_LOG_BYTES);
}

pub fn debug(module: &str, message: &str) {
    write(LogLevel::Debug, module, message);
}

pub fn info(module: &str, message: &str) {
    write(LogLevel::Info, module, message);
}

pub fn warn(module: &str, message: &str) {
    write(LogLevel::Warn, module, message);
}

pub fn error(module: &str, message: &str) {
    write(LogLevel::Error, module, message);
}

/// 兼容旧调用：等价于 `info("native", message)`（默认 verbose 关闭时不落盘）。
pub fn log(message: &str) {
    info("native", message);
}

fn command_ok_line(name: &str, elapsed_ms: u128) -> String {
    format!("cmd={name} elapsed_ms={elapsed_ms} ok")
}

fn command_err_line(name: &str, elapsed_ms: u128, code: &str, kind: ErrorKind) -> String {
    format!(
        "cmd={name} elapsed_ms={elapsed_ms} err={code} kind={}",
        kind.as_str()
    )
}

fn command_error_level(kind: ErrorKind) -> LogLevel {
    match kind {
        ErrorKind::Internal | ErrorKind::External => LogLevel::Error,
        _ => LogLevel::Warn,
    }
}

/// 记录一条命令执行结果（成功 / 失败 / 超时口径见日志行）。
///
/// - 成功：`cmd=<name> elapsed_ms=<n> ok`（info，默认不落盘，verbose 时记录）；
/// - 失败：`cmd=<name> elapsed_ms=<n> err=<code> kind=<kind>`（warn/error，默认落盘；
///   超时由 `kind=timeout` 标识，内部 / 外部错误用 error 级别，其余用 warn）。
/// 不记录任何命令参数。
pub fn log_command<T>(name: &str, elapsed: Duration, result: &Result<T, AppError>) {
    let elapsed_ms = elapsed.as_millis();
    match result {
        Ok(_) => info("command", &command_ok_line(name, elapsed_ms)),
        Err(err) => {
            let line = command_err_line(name, elapsed_ms, &err.code, err.kind);
            match command_error_level(err.kind) {
                LogLevel::Error => error("command", &line),
                _ => warn("command", &line),
            }
        }
    }
}

/// 记录一条无 `Result` 返回值的命令（如即时查询），语义同成功口径。
pub fn log_command_ok(name: &str, elapsed: Duration) {
    info("command", &command_ok_line(name, elapsed.as_millis()));
}

/// 路径脱敏：用户主目录前缀替换为 `~`，Windows / Unix 的 `Users/<name>` 段替换为 `<user>`。
pub fn redact_path(raw: &str) -> String {
    let mut out = raw.to_string();
    for key in ["USERPROFILE", "HOME"] {
        if let Ok(home) = std::env::var(key) {
            let home = home.trim();
            if !home.is_empty() {
                if let Some(index) = find_ignore_ascii_case(&out, home) {
                    out.replace_range(index..index + home.len(), "~");
                }
            }
        }
    }
    redact_users_segment(&out)
}

fn find_ignore_ascii_case(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    let hay = haystack.as_bytes();
    let lower_needle: Vec<u8> = needle
        .as_bytes()
        .iter()
        .map(u8::to_ascii_lowercase)
        .collect();
    for start in 0..=hay.len() - lower_needle.len() {
        if hay[start..start + lower_needle.len()]
            .iter()
            .map(u8::to_ascii_lowercase)
            .eq(lower_needle.iter().copied())
        {
            // 仅按 ASCII 字节边界匹配；路径通常为 ASCII 片段，需保证不切入多字节字符。
            if haystack.is_char_boundary(start)
                && haystack.is_char_boundary(start + lower_needle.len())
            {
                return Some(start);
            }
        }
    }
    None
}

fn redact_users_segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let lower = rest.to_ascii_lowercase();
        let next = ["\\users\\", "/users/"]
            .iter()
            .filter_map(|marker| lower.find(marker).map(|index| (index, marker.len())))
            .min_by_key(|(index, _)| *index);
        let Some((index, marker_len)) = next else {
            out.push_str(rest);
            break;
        };
        let after_marker = index + marker_len;
        out.push_str(&rest[..after_marker]);
        let tail = &rest[after_marker..];
        let segment_end = tail.find(['\\', '/']).unwrap_or(tail.len());
        if segment_end == 0 {
            out.push_str(tail);
            break;
        }
        out.push_str("<user>");
        rest = &tail[segment_end..];
    }
    out
}

/// 把响应正文压缩为单行并限长（仅用于错误提示，不用于诊断日志）。
pub fn summary(body: &str, limit: usize) -> String {
    let flattened = body
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !c.is_control())
        .collect::<String>();
    let collapsed = flattened.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > limit {
        let truncated: String = collapsed.chars().take(limit).collect();
        format!("{truncated}…")
    } else {
        collapsed
    }
}

fn timestamp() -> String {
    chrono::Local::now()
        .format("%Y-%m-%d %H:%M:%S%.3f")
        .to_string()
}

/// 日志文件的当前状态。
pub struct LogState {
    /// 日志文件绝对路径。
    pub path: PathBuf,
    /// 是否已有内容（文件是否存在）。
    pub exists: bool,
    /// 文件字节数；不存在时为 0。
    pub size_bytes: u64,
}

/// 读取日志文件的当前状态（不创建文件）。
pub fn log_state() -> LogState {
    let path = log_path();
    match std::fs::metadata(&path) {
        Ok(meta) => LogState {
            path,
            exists: true,
            size_bytes: meta.len(),
        },
        Err(_) => LogState {
            path,
            exists: false,
            size_bytes: 0,
        },
    }
}

/// 供应用内查看的日志内容。
pub struct LogContent {
    /// 日志文件绝对路径。
    pub path: PathBuf,
    /// 日志正文（受 `limit` 限制，必要时仅返回末尾部分）。
    pub content: String,
    /// 是否因超出限制而截断。
    pub truncated: bool,
    /// 文件完整字节数；不存在时为 0。
    pub size_bytes: u64,
}

/// 读取日志正文，最多返回末尾 `limit` 字节（按 UTF-8 边界对齐）。
///
/// 文件不存在时返回空内容而非报错，便于界面直接展示「尚无日志」。
pub fn read_tail(limit: usize) -> LogContent {
    read_tail_from(&log_path(), limit)
}

fn read_tail_from(path: &Path, limit: usize) -> LogContent {
    let path = path.to_path_buf();
    let Ok(bytes) = std::fs::read(&path) else {
        return LogContent {
            path,
            content: String::new(),
            truncated: false,
            size_bytes: 0,
        };
    };
    let size_bytes = bytes.len() as u64;
    if bytes.len() <= limit {
        return LogContent {
            path,
            content: String::from_utf8_lossy(&bytes).into_owned(),
            truncated: false,
            size_bytes,
        };
    }
    let start = bytes.len() - limit;
    let tail = String::from_utf8_lossy(&bytes[start..]).into_owned();
    // 丢掉可能被截断的首行残余，保证每行都是完整的一行。
    let content = match tail.find('\n') {
        Some(pos) => tail[pos + 1..].to_string(),
        None => tail,
    };
    LogContent {
        path,
        content,
        truncated: true,
        size_bytes,
    }
}

/// 清空诊断日志（含轮转文件）；文件不存在时视为已清空（幂等）。
pub fn clear() -> Result<(), AppError> {
    let mut guard = sink()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // 先释放常驻句柄，避免 Windows 下占用导致无法删除。
    guard.file = None;
    let path = guard.path.clone();
    drop(guard);
    clear_at(&path)
}

fn clear_at(path: &Path) -> Result<(), AppError> {
    for target in [path.to_path_buf(), rotated_path(path)] {
        match std::fs::remove_file(&target) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(AppError::new(
                    "DIAGNOSTICS_CLEAR_FAILED",
                    format!("清空诊断日志失败：{error}"),
                ))
            }
        }
    }
    Ok(())
}

/// 建议的导出文件名（可识别 + `.log` 扩展名）。
pub fn suggested_file_name() -> String {
    format!(
        "VibeAcross-diagnostics-{}.log",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    )
}

/// 把诊断日志导出到 `target`，返回写入的字节数。
///
/// - `overwrite == false` 且目标已存在时返回 `DIAGNOSTICS_TARGET_EXISTS`；
/// - 尚无日志内容时返回 `DIAGNOSTICS_MISSING`，绝不伪造一个空文件；
/// - 先在同目录写入临时文件再原子替换，避免留下损坏的半成品。
pub fn export_to(target: &Path, overwrite: bool) -> Result<u64, AppError> {
    if target.as_os_str().is_empty() {
        return Err(AppError::new(
            "DIAGNOSTICS_TARGET_INVALID",
            "未指定导出文件路径。",
        ));
    }
    if target.is_dir() {
        return Err(AppError::new(
            "DIAGNOSTICS_TARGET_INVALID",
            "导出路径指向一个目录，请选择文件名。",
        ));
    }
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(AppError::new(
                "DIAGNOSTICS_DIR_MISSING",
                format!("导出目录不存在：{}", parent.display()),
            ));
        }
    }
    if target.exists() && !overwrite {
        return Err(AppError::new(
            "DIAGNOSTICS_TARGET_EXISTS",
            "目标文件已存在，请选择其它名称或确认覆盖。",
        ));
    }

    let content = std::fs::read(log_path()).map_err(|error| {
        AppError::new(
            "DIAGNOSTICS_MISSING",
            format!("尚无诊断日志可导出，请先在应用中复现一次原生会话操作。（{error}）"),
        )
    })?;

    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let staging = parent.join(format!(
        ".vibeacross-diagnostics-{}.tmp",
        chrono::Local::now().format("%Y%m%d%H%M%S%.3f")
    ));
    let _ = std::fs::remove_file(&staging);
    if let Err(error) = std::fs::write(&staging, &content) {
        let _ = std::fs::remove_file(&staging);
        return Err(AppError::new(
            "DIAGNOSTICS_EXPORT_FAILED",
            format!("写入诊断日志失败：{error}"),
        ));
    }
    if let Err(error) = std::fs::rename(&staging, target) {
        let _ = std::fs::remove_file(&staging);
        return Err(AppError::new(
            "DIAGNOSTICS_EXPORT_FAILED",
            format!("保存诊断日志失败：{error}"),
        ));
    }
    Ok(content.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_flattens_and_truncates() {
        assert_eq!(summary("a\r\n\tb  c", 100), "a b c");
        let long = "x".repeat(400);
        let out = summary(&long, 300);
        assert!(out.chars().count() <= 301);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn summary_keeps_short_text_intact() {
        assert_eq!(
            summary("HTTP 405 Method Not Allowed", 300),
            "HTTP 405 Method Not Allowed"
        );
    }

    #[test]
    fn log_state_reports_path_without_creating_file() {
        let state = log_state();
        assert!(state
            .path
            .to_string_lossy()
            .ends_with("vibeacross-opencode.log"));
        if !state.exists {
            assert_eq!(state.size_bytes, 0);
        }
    }

    #[test]
    fn level_filter_defaults_to_warn_and_error_only() {
        assert!(!should_write(LogLevel::Debug, false));
        assert!(!should_write(LogLevel::Info, false));
        assert!(should_write(LogLevel::Warn, false));
        assert!(should_write(LogLevel::Error, false));
        for level in [
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ] {
            assert!(should_write(level, true), "verbose 开启后应全部写入");
        }
    }

    #[test]
    fn command_lines_follow_agreed_format_and_levels() {
        assert_eq!(
            command_ok_line("list_projects", 12),
            "cmd=list_projects elapsed_ms=12 ok"
        );
        assert_eq!(
            command_err_line("launch_project", 34, "NATIVE_TIMEOUT", ErrorKind::Timeout),
            "cmd=launch_project elapsed_ms=34 err=NATIVE_TIMEOUT kind=timeout"
        );
        assert_eq!(command_error_level(ErrorKind::Timeout), LogLevel::Warn);
        assert_eq!(command_error_level(ErrorKind::External), LogLevel::Error);
        assert_eq!(command_error_level(ErrorKind::Internal), LogLevel::Error);
        assert_eq!(command_error_level(ErrorKind::Validation), LogLevel::Warn);
    }

    #[test]
    fn appended_lines_rotate_before_exceeding_limit() {
        let dir = std::env::temp_dir().join(format!(
            "vibeacross-diag-rotate-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("vibeacross-opencode.log");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(rotated_path(&path));

        let mut sink = LogSink::new(path.clone());
        let line = format!("{}\n", "x".repeat(59));
        for _ in 0..6 {
            sink.append(&line, 200);
        }
        assert!(path.is_file());
        assert!(rotated_path(&path).is_file(), "超过上限应在写入前轮转为 .1");
        assert!(std::fs::metadata(&path).unwrap().len() < 200);
        let rotated = std::fs::metadata(rotated_path(&path)).unwrap();
        assert!(rotated.len() >= 120 && rotated.len() <= 200);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn first_write_rotates_preexisting_oversized_log() {
        let dir = std::env::temp_dir().join(format!(
            "vibeacross-diag-rotate-existing-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("vibeacross-opencode.log");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(rotated_path(&path));
        std::fs::write(&path, "old-line\n".repeat(40)).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() > 200);

        let mut sink = LogSink::new(path.clone());
        sink.append("new-line\n", 200);

        assert!(
            rotated_path(&path).is_file(),
            "首次写入前也应轮转已有超大日志"
        );
        let current = std::fs::read_to_string(&path).unwrap();
        assert_eq!(current, "new-line\n");
        let rotated = std::fs::read_to_string(rotated_path(&path)).unwrap();
        assert!(rotated.contains("old-line"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn redacts_user_names_in_paths() {
        assert_eq!(
            redact_path(r"C:/Users/ZZZ/AppData/Local/Temp/proj"),
            r"C:/Users/<user>/AppData/Local/Temp/proj"
        );
        assert_eq!(
            redact_path("/Users/alice/works/proj"),
            "/Users/<user>/works/proj"
        );
        assert_eq!(
            redact_path("c:/users/Bob/file.txt"),
            "c:/users/<user>/file.txt"
        );
    }

    #[test]
    fn export_copies_log_and_honours_overwrite() {
        warn("test", "export-test-marker-12345");
        let dir = std::env::temp_dir().join(format!(
            "vibeacross-diag-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("out.log");
        let _ = std::fs::remove_file(&target);

        let size = export_to(&target, false).unwrap();
        assert!(size > 0);
        let text = std::fs::read_to_string(&target).unwrap();
        assert!(text.contains("export-test-marker-12345"));

        assert_eq!(
            export_to(&target, false).unwrap_err().code,
            "DIAGNOSTICS_TARGET_EXISTS"
        );
        assert!(export_to(&target, true).is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_rejects_directory_target() {
        let dir = std::env::temp_dir();
        assert_eq!(
            export_to(&dir, false).unwrap_err().code,
            "DIAGNOSTICS_TARGET_INVALID"
        );
    }

    #[test]
    fn suggested_file_name_has_log_extension() {
        let name = suggested_file_name();
        assert!(name.starts_with("VibeAcross-diagnostics-"));
        assert!(name.ends_with(".log"));
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vibeacross-diag-test-{}-{}",
            std::process::id(),
            name
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("vibeacross-opencode.log")
    }

    #[test]
    fn read_tail_returns_recent_lines_and_flags_truncation() {
        let path = scratch("tail");
        let text = "[a] first\n[b] second\n[c] third\n";
        std::fs::write(&path, text).unwrap();

        let full = read_tail_from(&path, 1024);
        assert!(full.content.contains("first"));
        assert!(full.content.contains("third"));
        assert!(!full.truncated);
        assert_eq!(full.size_bytes, text.len() as u64);

        // 极小限制必然截断，且不应残留半行。
        let tiny = read_tail_from(&path, 12);
        assert!(tiny.truncated);
        assert!(tiny
            .content
            .lines()
            .all(|line| line.is_empty() || line.starts_with('[')));

        // 文件不存在时返回空内容而非报错。
        let missing = read_tail_from(&path.with_extension("missing"), 1024);
        assert!(missing.content.is_empty());
        assert_eq!(missing.size_bytes, 0);

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn clear_is_idempotent() {
        let path = scratch("clear");
        std::fs::write(&path, "some log line\n").unwrap();
        clear_at(&path).unwrap();
        assert!(!path.exists());
        // 再次清空不应报错。
        clear_at(&path).unwrap();
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
