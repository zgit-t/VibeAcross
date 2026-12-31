use serde::Serialize;

/// 统一的后端错误类型。
///
/// 序列化后形如 `{ "code": "PROJECT_DUPLICATE", "message": "..." }`，
/// 前端可依据稳定的 `code` 做分支处理，并直接展示 `message`。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    /// 可选的结构化补充信息（如冲突资源类型与 id）；无补充信息时不参与序列化。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
        }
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

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        if let rusqlite::Error::SqliteFailure(code, _) = &error {
            if code.code == rusqlite::ErrorCode::ConstraintViolation {
                return AppError::new("DB_CONSTRAINT", "数据违反唯一性或完整性约束。");
            }
        }
        AppError::new("DB_ERROR", format!("数据库操作失败：{error}"))
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        AppError::new("IO_ERROR", format!("文件系统操作失败：{error}"))
    }
}
