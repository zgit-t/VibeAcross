use crate::error::AppError;
use crate::models::AppSettings;
use crate::projects::normalize_existing_dir;
use rusqlite::{params, Connection, OptionalExtension};

const KEY_DEFAULT_FOLDER: &str = "default_project_folder";
const KEY_THEME: &str = "theme";
const KEY_SHOW_LAST_CONTEXT: &str = "show_last_context_on_startup";
const KEY_AUTO_RESTORE: &str = "auto_restore_last_context";
const KEY_LANGUAGE: &str = "language";
const KEY_AUTO_UPDATE: &str = "auto_update";

/// 最近一次「全量」工具检测时间；从未全量检测时为缺失。
pub const KEY_TOOLS_LAST_DETECTION: &str = "tools_last_detection_at";

/// 诊断日志 verbose 开关（KV 值 `"1"` 开启 info/debug 日志；默认关闭）。
pub const KEY_DIAGNOSTICS_VERBOSE: &str = "diagnostics_verbose";

/// 读取诊断日志 verbose 开关（缺失或非 `"1"` 视为关闭）。
pub fn diagnostics_verbose_enabled(conn: &Connection) -> Result<bool, AppError> {
    Ok(read_setting(conn, KEY_DIAGNOSTICS_VERBOSE)?.as_deref() == Some("1"))
}

/// 规范主题值域（N3）：6 套显式色板 + `system`；历史别名 `light`/`dark` 写入时规范化。
const VALID_THEMES: &[&str] = &[
    "midnight",
    "cloud",
    "aurora",
    "mint",
    "sunset",
    "oled",
    "system",
];

/// 写入规范化：去首尾空白、小写；`light → cloud`、`dark → midnight`；空串视为清除。
/// 未知非空值返回 `SETTING_INVALID_THEME`（消息列出 7 个合法值）。
fn normalize_theme_for_write(raw: &str) -> Result<Option<String>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let normalized = trimmed.to_ascii_lowercase();
    let canonical = match normalized.as_str() {
        "light" => "cloud",
        "dark" => "midnight",
        other if VALID_THEMES.contains(&other) => other,
        _ => {
            return Err(AppError::new(
                "SETTING_INVALID_THEME",
                "主题设置无效，仅支持 midnight、cloud、aurora、mint、sunset、oled、system。",
            ));
        }
    };
    Ok(Some(canonical.to_string()))
}

/// 读取规范化（严格读取）：规范 ID 原样；历史别名 `light → cloud`、`dark → midnight`；
/// 缺失或其它异常值（含大小写异常）一律回落 `system`。永不回写数据库。
fn normalize_theme_for_read(raw: Option<&str>) -> String {
    match raw {
        Some("light") => "cloud".to_string(),
        Some("dark") => "midnight".to_string(),
        Some(value) if VALID_THEMES.contains(&value) => value.to_string(),
        _ => "system".to_string(),
    }
}

/// 规范化界面语言：统一为 `zh-CN` / `en-US`，其余值视为非法。
fn normalize_language(raw: &str) -> Result<String, AppError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "zh-cn" | "zh" | "zh-hans" => Ok("zh-CN".to_string()),
        "en-us" | "en" => Ok("en-US".to_string()),
        _ => Err(AppError::new(
            "SETTING_INVALID_LANGUAGE",
            "语言设置无效，仅支持 zh-CN、en-US。",
        )),
    }
}

pub fn read_setting(conn: &Connection, key: &str) -> Result<Option<String>, AppError> {
    Ok(conn
        .query_row(
            "SELECT value FROM app_settings WHERE key = ?1",
            [key],
            |row| row.get::<_, String>(0),
        )
        .optional()?)
}

pub fn write_setting(conn: &Connection, key: &str, value: Option<&str>) -> Result<(), AppError> {
    match value {
        Some(text) if !text.is_empty() => {
            let now = crate::now_iso();
            conn.execute(
                "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                params![key, text, now],
            )?;
        }
        _ => {
            conn.execute("DELETE FROM app_settings WHERE key = ?1", [key])?;
        }
    }
    Ok(())
}

/// 读取布尔设置：仅当值为 "1" 时为 true，其余（缺失）为 false。
fn read_flag(conn: &Connection, key: &str) -> Result<bool, AppError> {
    Ok(read_setting(conn, key)?.as_deref() == Some("1"))
}

/// 写入布尔设置：true 写入 "1"，false 删除该项。
fn write_flag(conn: &Connection, key: &str, value: bool) -> Result<(), AppError> {
    write_setting(conn, key, value.then_some("1"))
}

/// 读取「默认为 true」的布尔设置：缺失时为 true，"0"/"false" 为 false，其余为 true。
fn read_flag_default_true(conn: &Connection, key: &str) -> Result<bool, AppError> {
    Ok(match read_setting(conn, key)?.as_deref() {
        None => true,
        Some("0") | Some("false") => false,
        Some(_) => true,
    })
}

/// 写入「默认为 true」的布尔设置：显式保存 "1"/"0"，避免把「未设置」与「显式关闭」混淆。
fn write_flag_explicit(conn: &Connection, key: &str, value: bool) -> Result<(), AppError> {
    write_setting(conn, key, Some(if value { "1" } else { "0" }))
}

/// 读取应用设置；缺失项返回 `None` / 安全默认值，由前端决定展示。
pub fn get_settings(conn: &Connection) -> Result<AppSettings, AppError> {
    // 刷新诊断日志 verbose 开关的进程内缓存（KV 变更后经设置读取即生效）。
    crate::native::diagnostics::set_verbose(diagnostics_verbose_enabled(conn)?);
    Ok(AppSettings {
        default_project_folder: read_setting(conn, KEY_DEFAULT_FOLDER)?,
        theme: Some(normalize_theme_for_read(
            read_setting(conn, KEY_THEME)?.as_deref(),
        )),
        show_last_context_on_startup: read_flag_default_true(conn, KEY_SHOW_LAST_CONTEXT)?,
        auto_restore_last_context: read_flag(conn, KEY_AUTO_RESTORE)?,
        language: read_setting(conn, KEY_LANGUAGE)?,
        auto_update: read_flag(conn, KEY_AUTO_UPDATE)?,
    })
}

/// 悬浮窗仅可修改主题：比较传入设置与当前存储值的非 `theme` 字段（规范化后），
/// 任一字段不同 → `WINDOW_NOT_ALLOWED`（不落库）。
///
/// 由命令层在同一数据库连接内、写入之前调用，与写入共享同一把连接锁。
pub fn ensure_floating_update_allowed(
    conn: &Connection,
    incoming: &AppSettings,
) -> Result<(), AppError> {
    let current = get_settings(conn)?;
    let folder_changed = normalize_folder_for_compare(incoming.default_project_folder.as_deref())
        != normalize_folder_for_compare(current.default_project_folder.as_deref());
    let language_changed = normalize_language_for_compare(incoming.language.as_deref())
        != normalize_language_for_compare(current.language.as_deref());
    let flags_changed = incoming.show_last_context_on_startup
        != current.show_last_context_on_startup
        || incoming.auto_restore_last_context != current.auto_restore_last_context
        || incoming.auto_update != current.auto_update;

    if folder_changed || language_changed || flags_changed {
        return Err(AppError::new(
            "WINDOW_NOT_ALLOWED",
            "悬浮窗仅可修改主题设置，其它设置请在主窗口修改。",
        ));
    }
    Ok(())
}

fn normalize_folder_for_compare(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn normalize_language_for_compare(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|raw| normalize_language(raw).unwrap_or_else(|_| raw.to_ascii_lowercase()))
}

/// 写入应用设置。
///
/// 若 `default_project_folder` 指向不可访问的目录，返回错误且不修改任何设置，
/// 保证原有的有效设置不被打乱。
pub fn update_settings(conn: &Connection, incoming: AppSettings) -> Result<AppSettings, AppError> {
    // 先整体校验，再落库，避免出现半写入状态。
    let folder = match incoming.default_project_folder.as_deref() {
        Some(raw) if !raw.trim().is_empty() => Some(normalize_existing_dir(raw)?),
        _ => None,
    };

    let theme = match incoming.theme.as_deref() {
        Some(raw) => normalize_theme_for_write(raw)?,
        None => None,
    };

    let language = match incoming.language.as_deref() {
        Some(raw) if !raw.trim().is_empty() => Some(normalize_language(raw)?),
        _ => None,
    };

    write_setting(conn, KEY_DEFAULT_FOLDER, folder.as_deref())?;
    write_setting(conn, KEY_THEME, theme.as_deref())?;
    write_flag_explicit(
        conn,
        KEY_SHOW_LAST_CONTEXT,
        incoming.show_last_context_on_startup,
    )?;
    write_flag(conn, KEY_AUTO_RESTORE, incoming.auto_restore_last_context)?;
    write_setting(conn, KEY_LANGUAGE, language.as_deref())?;
    write_flag(conn, KEY_AUTO_UPDATE, incoming.auto_update)?;

    get_settings(conn)
}
