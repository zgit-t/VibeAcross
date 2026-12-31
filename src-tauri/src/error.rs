use serde::Serialize;

/// 错误类别（面向前端按类别分支，不改变既有 `code` / `message` 语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    Validation,
    Conflict,
    NotFound,
    Timeout,
    External,
    Unavailable,
    Internal,
    Partial,
}

impl ErrorKind {
    /// 与序列化一致的稳定字符串表示（用于日志统计）。
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::Validation => "validation",
            ErrorKind::Conflict => "conflict",
            ErrorKind::NotFound => "notFound",
            ErrorKind::Timeout => "timeout",
            ErrorKind::External => "external",
            ErrorKind::Unavailable => "unavailable",
            ErrorKind::Internal => "internal",
            ErrorKind::Partial => "partial",
        }
    }
}

/// 统一的后端错误类型。
///
/// 序列化后形如 `{ "code": "PROJECT_DUPLICATE", "message": "...", "kind": "conflict",
/// "retryable": false }`，前端可依据稳定的 `code` 做分支处理，并直接展示 `message`。
/// `detail` / `details` 为可选的诊断补充信息，默认不参与界面展示（`None` 时不序列化）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    /// 错误类别（向后兼容新增字段）。
    pub kind: ErrorKind,
    /// 是否值得重试（向后兼容新增字段）。
    pub retryable: bool,
    /// 面向诊断的补充细节（如底层 SQLite 原文）；默认不展示给用户。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// 结构化补充信息（如冲突资源类型与 id）；无补充信息时不参与序列化。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        let code = code.into();
        let (kind, retryable) = classify_code(&code);
        Self {
            code,
            message: message.into(),
            kind,
            retryable,
            detail: None,
            details: None,
        }
    }

    /// 附加诊断细节（链式调用）。
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// 显式覆盖类别与可重试标记（链式调用）。
    pub fn with_kind(mut self, kind: ErrorKind, retryable: bool) -> Self {
        self.kind = kind;
        self.retryable = retryable;
        self
    }

    /// 附加结构化补充信息（链式调用）。
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    /// 锁外操作写回时发现基线已过期：不覆盖新值，返回 `CONFLICT_STALE`。
    pub fn conflict(resource: &str, id: &str) -> Self {
        Self::new(
            "CONFLICT_STALE",
            format!("数据在操作期间已被其它操作修改（{resource}：{id}），本次未覆盖新内容，请刷新后重试。"),
        )
        .with_details(serde_json::json!({
            "resource": resource,
            "id": id,
        }))
    }
}

/// 按错误码推导默认类别与可重试性。
///
/// `code` 仍是稳定契约；未列入的错误码回退为 `internal` 且不可重试。
/// `retryable` 仅对可能因瞬时状态恢复的错误置 `true`（锁失败、超时、服务/进程尚未就绪、
/// 外部 I/O 失败）；校验失败、冲突、未找到、能力不支持、认证被拒与确定性失败一律 `false`。
pub fn classify_code(code: &str) -> (ErrorKind, bool) {
    use ErrorKind::*;
    match code {
        // ---- 冲突类 ----
        "CONFLICT_STALE" | "LAUNCH_DUPLICATE" => (Conflict, true),
        "SESSION_IDENTITY_CONFLICT"
        | "SESSION_NATIVE_CLAIMED_ELSEWHERE"
        | "SESSION_NATIVE_CLAIM_CONFLICT"
        | "SESSION_NATIVE_ID_DUPLICATE"
        | "PROJECT_DUPLICATE"
        | "PROJECT_TOOL_EXISTS"
        | "TOOL_DUPLICATE"
        | "TARGET_EXISTS"
        | "BACKUP_TARGET_EXISTS"
        | "DIAGNOSTICS_TARGET_EXISTS"
        | "PROJECT_PATH_CHANGED" => (Conflict, false),

        // ---- 未找到类 ----
        "PROJECT_NOT_FOUND"
        | "TASK_NOT_FOUND"
        | "SESSION_NOT_FOUND"
        | "WORKSPACE_NOT_FOUND"
        | "TOOL_NOT_FOUND"
        | "PROJECT_TOOL_NOT_FOUND"
        | "BACKUP_NOT_FOUND"
        | "NATIVE_SESSION_MISSING"
        | "SESSION_ASSOCIATION_MISSING"
        | "PATH_NOT_FOUND"
        | "PATH_MISSING"
        | "PROJECT_PATH_MISSING"
        | "BACKUP_DIR_MISSING"
        | "DIAGNOSTICS_DIR_MISSING"
        | "DIAGNOSTICS_MISSING" => (NotFound, false),

        // ---- 超时类（可重试）----
        "NATIVE_TIMEOUT" | "NATIVE_HTTP_TIMEOUT" | "NATIVE_SERVER_TIMEOUT" => (Timeout, true),

        // ---- 校验类 ----
        // 窗口来源不符合要求：属于调用校验失败，重试同一来源不会成功。
        "WINDOW_NOT_ALLOWED" | "CONFIRM_REQUIRED_IN_MAIN" => (Validation, false),
        "PROJECT_NAME_EMPTY"
        | "PROJECT_NAME_INVALID"
        | "PROJECT_NAME_INVALID_CHAR"
        | "PROJECT_NAME_RESERVED"
        | "PROJECT_NAME_TOO_LONG"
        | "PROJECT_TOOL_PROJECT_REQUIRED"
        | "PROJECT_TOOL_TOOL_REQUIRED"
        | "TASK_TITLE_EMPTY"
        | "TASK_TITLE_TOO_LONG"
        | "TASK_DESCRIPTION_TOO_LONG"
        | "TASK_DUE_DATE_INVALID"
        | "TASK_PROJECT_REQUIRED"
        | "SESSION_NAME_EMPTY"
        | "SESSION_NAME_TOO_LONG"
        | "SESSION_NATIVE_ID_REQUIRED"
        | "SESSION_NATIVE_ID_TOO_LONG"
        | "SESSION_DIR_OUTSIDE_PROJECT"
        | "SESSION_PROJECT_REQUIRED"
        | "SESSION_TOOL_REQUIRED"
        | "SESSION_STATUS_INVALID"
        | "SESSION_IDENTITY_INVALID"
        | "WORKSPACE_LABEL_TOO_LONG"
        | "WORKSPACE_PROJECT_REQUIRED"
        | "WORKSPACE_TASK_MISMATCH"
        | "SETTING_INVALID_LANGUAGE"
        | "SETTING_INVALID_THEME"
        | "TOOL_NAME_EMPTY"
        | "TOOL_TYPE_REQUIRED"
        | "TOOL_CONFIG_REQUIRED"
        | "TOOL_UNKNOWN"
        | "PATH_EMPTY"
        | "PATH_NOT_ABSOLUTE"
        | "PATH_NOT_A_FILE"
        | "PATH_NOT_DIR"
        | "PATH_IS_LINK"
        | "PATH_UNSAFE"
        | "PATH_UNSAFE_ROOT"
        | "PROJECT_PATH_NOT_DIR"
        | "PROJECT_PATH_INACCESSIBLE"
        | "LAUNCH_UNSAFE_PATH"
        | "LAUNCH_NEEDS_CONFIGURATION"
        | "NATIVE_UNSAFE_ARG"
        | "NATIVE_HTTP_HOST"
        | "OPEN_URL_INVALID"
        | "BACKUP_TARGET_INVALID"
        | "BACKUP_INVALID"
        | "BACKUP_INCOMPATIBLE"
        | "BACKUP_TARGET_IS_LIVE"
        | "RESTORE_SOURCE_IS_LIVE"
        | "RESTORE_LEVEL_UNSUPPORTED"
        | "DIAGNOSTICS_TARGET_INVALID" => (Validation, false),

        // ---- 不可用 / 能力不支持类 ----
        "TOOL_NOT_READY" => (Unavailable, true),
        "LAUNCH_UNSUPPORTED"
        | "OPEN_UNSUPPORTED"
        | "NATIVE_CAPABILITY_UNSUPPORTED"
        | "NATIVE_API_UNSUPPORTED"
        | "NATIVE_CREATE_UNSUPPORTED"
        | "NATIVE_CREATE_NOT_VERIFIED"
        | "NATIVE_DELETE_UNSUPPORTED"
        | "NATIVE_DELETE_NOT_VERIFIED"
        | "NATIVE_LIST_UNSUPPORTED"
        | "NATIVE_RENAME_UNSUPPORTED"
        | "NATIVE_RESTORE_UNSUPPORTED"
        | "NATIVE_SESSION_DELETED"
        | "SESSION_NO_NATIVE_ID" => (Unavailable, false),

        // ---- 外部依赖 / 进程 / 协议类 ----
        "NATIVE_HTTP_CONNECT"
        | "NATIVE_HTTP_READ"
        | "NATIVE_HTTP_WRITE"
        | "NATIVE_HTTP_INVALID"
        |         "NATIVE_PORT"
        | "NATIVE_API_DISCOVERY"
        | "NATIVE_CREATE_FAILED"
        | "NATIVE_GET_FAILED"
        | "NATIVE_DELETE_FAILED"
        | "NATIVE_RENAME_FAILED"
        | "NATIVE_LIST_FAILED"
        | "NATIVE_RUN_FAILED"
        | "NATIVE_SERVER_FAILED"
        | "NATIVE_LAUNCH_FAILED"
        | "NATIVE_SESSION_PERSIST_FAILED"
        | "LAUNCH_FAILED"
        | "OPEN_FAILED"
        | "RESTORE_COPY_FAILED"
        | "RESTORE_REPLACE_FAILED"
        | "RESTORE_SIDECAR_FAILED"
        | "DIR_DELETE_FAILED" => (External, true),
        "NATIVE_RESPONSE"
        | "NATIVE_AUTH_FAILED"
        | "BACKUP_CORRUPTED"
        | "BACKUP_FAILED"
        | "RESTORE_FAILED"
        | "RESTORE_PROTECTIVE_BACKUP_FAILED"
        | "RESTORE_VERIFY_FAILED"
        | "RESTORE_ROLLBACK_FAILED" => (External, false),

        // ---- 其余为内部错误 ----
        "DB_ERROR" | "DB_LOCK_FAILED" => (Internal, true),
        "TASK_JOIN_FAILED"
        | "IO_ERROR"
        | "NATIVE_STORE_STRUCTURE"
        | "DB_CONSTRAINT"
        | "DB_CORRUPTED"
        | "DB_DIR_CREATE_FAILED"
        | "DB_OPEN_FAILED"
        | "MIGRATION_FAILED"
        | "DB_VERSION_UNSUPPORTED"
        | "DIR_CREATE_FAILED"
        | "DIAGNOSTICS_CLEAR_FAILED"
        | "DIAGNOSTICS_EXPORT_FAILED" => (Internal, false),
        _ => (Internal, false),
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        let detail = error.to_string();
        if let rusqlite::Error::SqliteFailure(code, _) = &error {
            if code.code == rusqlite::ErrorCode::ConstraintViolation {
                return AppError::new("DB_CONSTRAINT", "数据违反唯一性或完整性约束。")
                    .with_detail(detail);
            }
        }
        AppError::new("DB_ERROR", "数据库操作失败，请稍后重试。").with_detail(detail)
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        AppError::new("IO_ERROR", format!("文件系统操作失败：{error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_kind_and_retryable_with_legacy_fields() {
        let error = AppError::new("NATIVE_TIMEOUT", "超时");
        let value = serde_json::to_value(&error).unwrap();
        assert_eq!(value["code"], "NATIVE_TIMEOUT");
        assert_eq!(value["message"], "超时");
        assert_eq!(value["kind"], "timeout");
        assert_eq!(value["retryable"], true);
        assert!(value.get("detail").is_none(), "无 detail 时不序列化");
        assert!(value.get("details").is_none());

        let conflict = AppError::conflict("session", "s1");
        let value = serde_json::to_value(&conflict).unwrap();
        assert_eq!(value["kind"], "conflict");
        assert_eq!(value["retryable"], true);
        assert_eq!(value["details"]["resource"], "session");
    }

    #[test]
    fn serializes_all_kinds_with_camel_case_names() {
        let cases = [
            (ErrorKind::Validation, "validation"),
            (ErrorKind::Conflict, "conflict"),
            (ErrorKind::NotFound, "notFound"),
            (ErrorKind::Timeout, "timeout"),
            (ErrorKind::External, "external"),
            (ErrorKind::Unavailable, "unavailable"),
            (ErrorKind::Internal, "internal"),
            (ErrorKind::Partial, "partial"),
        ];
        for (kind, expected) in cases {
            assert_eq!(
                serde_json::to_string(&kind).unwrap(),
                format!("\"{expected}\"")
            );
            assert_eq!(kind.as_str(), expected);
        }
    }

    #[test]
    fn classifies_representative_codes_and_falls_back_to_internal() {
        assert_eq!(
            classify_code("PROJECT_NAME_EMPTY"),
            (ErrorKind::Validation, false)
        );
        assert_eq!(
            classify_code("PROJECT_NOT_FOUND"),
            (ErrorKind::NotFound, false)
        );
        assert_eq!(
            classify_code("NATIVE_SERVER_TIMEOUT"),
            (ErrorKind::Timeout, true)
        );
        assert_eq!(
            classify_code("TOOL_NOT_READY"),
            (ErrorKind::Unavailable, true)
        );
        assert_eq!(classify_code("LAUNCH_FAILED"), (ErrorKind::External, true));
        assert_eq!(
            classify_code("NATIVE_RESPONSE"),
            (ErrorKind::External, false)
        );
        assert_eq!(
            classify_code("SOME_FUTURE_CODE"),
            (ErrorKind::Internal, false)
        );
        // 认证被拒属确定性失败：同一凭据重试不会成功。
        assert_eq!(
            classify_code("NATIVE_AUTH_FAILED"),
            (ErrorKind::External, false)
        );
        // 内部哨兵码（不直接外泄）显式归入内部类。
        assert_eq!(
            classify_code("NATIVE_STORE_STRUCTURE"),
            (ErrorKind::Internal, false)
        );
        // 超时类必须可重试；校验类一律不可重试。
        assert!(classify_code("NATIVE_HTTP_TIMEOUT").1);
        assert!(!classify_code("PATH_EMPTY").1);
        // 可重试只用于瞬时状态（锁 / 超时 / 服务尚未就绪），校验与冲突类不可重试。
        for code in [
            "PROJECT_DUPLICATE",
            "PROJECT_NAME_EMPTY",
            "TOOL_NOT_FOUND",
            "WINDOW_NOT_ALLOWED",
            "NATIVE_CREATE_UNSUPPORTED",
            "BACKUP_INVALID",
        ] {
            assert!(!classify_code(code).1, "{code} 不应可重试");
        }
        for code in [
            "CONFLICT_STALE",
            "NATIVE_TIMEOUT",
            "TOOL_NOT_READY",
            "DB_ERROR",
            "DB_LOCK_FAILED",
            "LAUNCH_FAILED",
        ] {
            assert!(classify_code(code).1, "{code} 应可重试");
        }
    }

    #[test]
    fn detail_is_not_part_of_display_or_message() {
        let error = AppError::new("DB_ERROR", "数据库操作失败，请稍后重试。")
            .with_detail("SQLITE_BUSY: database is locked");
        assert_eq!(
            error.detail.as_deref(),
            Some("SQLITE_BUSY: database is locked")
        );
        let displayed = format!("{error}");
        assert!(!displayed.contains("SQLITE_BUSY"), "detail 不进默认展示");
        assert_eq!(error.message, "数据库操作失败，请稍后重试。");
        let value = serde_json::to_value(&error).unwrap();
        assert_eq!(value["detail"], "SQLITE_BUSY: database is locked");
        assert_eq!(value["kind"], "internal");
        assert_eq!(value["retryable"], true);
    }

    #[test]
    fn sqlite_errors_move_raw_text_to_detail() {
        let sqlite = rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(5),
            Some("database is locked".to_string()),
        );
        let error: AppError = sqlite.into();
        assert_eq!(error.code, "DB_ERROR");
        assert_eq!(error.message, "数据库操作失败，请稍后重试。");
        assert!(error
            .detail
            .unwrap_or_default()
            .contains("database is locked"));
    }
}
