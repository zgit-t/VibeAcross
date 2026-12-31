//! 历史会话的**结构化**能力与数据来源说明，以及查询结果状态。
//!
//! 设计目标：让用户清楚知道「历史会话从哪里来、读到了什么、能不能恢复」，
//! 并严格区分「查到了 / 没有历史 / 数据源不存在 / 无法读取 / 结构不受支持」，
//! 绝不因为「发现了数据库文件或 memory 目录」就宣称历史查询成功。
//!
//! 本模块只描述**静态能力**（每款工具的来源类型与完整度）与**查询状态**，
//! 不读取任何对话正文，也不修改任何工具数据。

use serde::Serialize;

use super::NativeSessionInfo;

/// 历史会话的数据来源类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HistorySourceKind {
    /// 官方服务 / CLI 接口（如 OpenCode 的 serve / session list）。
    Service,
    /// 本地转录文件（如 Claude Code / Cursor 的 JSONL）。
    TranscriptFile,
    /// 本地会话数据库（如 WorkBuddy 的 SQLite）。
    SessionDatabase,
    /// 会话记忆摘要（如 Trae CN 的 session_memory）。
    MemorySummary,
    /// 没有可读的历史来源。
    None,
}

/// 记录相对「完整原生会话」的完整度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HistoryCompleteness {
    /// 完整的原生会话记录（可定位到工具中的真实会话）。
    FullNative,
    /// 仅原生的会话元数据（标识 / 标题 / 时间）。
    MetadataOnly,
    /// 仅会话记忆摘要（不是完整转录）。
    SummaryOnly,
    /// 没有可用记录。
    None,
}

/// 某款工具历史会话来源的结构化说明（面向用户如实交代来源与限制）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySource {
    pub kind: HistorySourceKind,
    pub completeness: HistoryCompleteness,
    /// 是否能取得稳定的原生会话标识。
    pub stable_native_id: bool,
    /// 我们是否读取完整消息记录（本应用一律不读取对话正文）。
    pub reads_messages: bool,
    /// 是否支持恢复到工具中的指定会话。
    pub can_restore: bool,
    /// 来源的一句话说明（供界面展示）。
    pub summary: String,
    /// 已知限制（供界面展示）。
    pub limitations: String,
}

impl HistorySource {
    /// 返回某款工具的历史来源说明；唯一数据源为 `capability::TABLE`。
    pub fn for_tool(tool_id: &str) -> HistorySource {
        crate::native::capability::history_source_for(tool_id)
    }
}

/// 一次历史查询的**数据源状态**。刻意把「没有历史」与「读取失败」等区分开。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HistoryQueryState {
    /// 数据源存在且可读取（可能 0 条记录，即确实还没有历史）。
    Available,
    /// 数据源不存在（该工具尚未在本机产生历史数据）。
    SourceMissing,
    /// 数据源存在但无法读取（权限 / IO / 解析失败）。
    Unreadable,
    /// 数据源存在但结构不受支持（如加密数据库 / 未知格式）。
    StructureUnsupported,
}

/// 一次历史查询的结果：状态 + 枚举到的会话（可能为空）。
#[derive(Debug, Clone)]
pub struct HistoryListing {
    pub state: HistoryQueryState,
    pub items: Vec<NativeSessionInfo>,
}

impl HistoryListing {
    pub fn available(items: Vec<NativeSessionInfo>) -> Self {
        Self {
            state: HistoryQueryState::Available,
            items,
        }
    }

    pub fn source_missing() -> Self {
        Self {
            state: HistoryQueryState::SourceMissing,
            items: Vec::new(),
        }
    }

    pub fn unreadable() -> Self {
        Self {
            state: HistoryQueryState::Unreadable,
            items: Vec::new(),
        }
    }

    pub fn structure_unsupported() -> Self {
        Self {
            state: HistoryQueryState::StructureUnsupported,
            items: Vec::new(),
        }
    }

    /// 把能力不支持 / 未核实的错误如实转换为「结构不受支持」以外的错误，交由上层处理。
    pub fn is_available(&self) -> bool {
        self.state == HistoryQueryState::Available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_tools_report_expected_source_kind_and_completeness() {
        assert_eq!(
            HistorySource::for_tool("cursor").kind,
            HistorySourceKind::TranscriptFile
        );
        assert_eq!(
            HistorySource::for_tool("trae").completeness,
            HistoryCompleteness::SummaryOnly
        );
        let solo = HistorySource::for_tool("trae-solo");
        assert_eq!(solo.kind, HistorySourceKind::SessionDatabase);
        assert_eq!(solo.completeness, HistoryCompleteness::None);
        assert!(!solo.stable_native_id);
        assert!(!solo.can_restore);
        assert_eq!(
            HistorySource::for_tool("workbuddy").completeness,
            HistoryCompleteness::MetadataOnly
        );
        assert_eq!(
            HistorySource::for_tool("opencode").completeness,
            HistoryCompleteness::FullNative
        );
        let desktop = HistorySource::for_tool("opencode-desktop");
        assert_eq!(desktop.kind, HistorySourceKind::SessionDatabase);
        assert_eq!(desktop.completeness, HistoryCompleteness::FullNative);
    }

    #[test]
    fn restore_is_only_claimed_where_backend_actually_supports_it() {
        assert!(HistorySource::for_tool("opencode").can_restore);
        assert!(HistorySource::for_tool("claude-code").can_restore);
        assert!(!HistorySource::for_tool("cursor").can_restore);
        assert!(!HistorySource::for_tool("trae").can_restore);
        assert!(!HistorySource::for_tool("trae-solo").can_restore);
        assert!(!HistorySource::for_tool("workbuddy").can_restore);
    }

    #[test]
    fn unknown_tool_is_reported_as_unverified_not_supported() {
        let source = HistorySource::for_tool("codex-cli");
        assert_eq!(source.kind, HistorySourceKind::None);
        assert_eq!(source.completeness, HistoryCompleteness::None);
        assert!(!source.stable_native_id);
        assert!(!source.can_restore);
    }

    #[test]
    fn opencode_desktop_has_shared_local_store_and_is_distinct_from_cli_kind() {
        let desktop = HistorySource::for_tool("opencode-desktop");
        assert_eq!(desktop.kind, HistorySourceKind::SessionDatabase);
        assert_eq!(desktop.completeness, HistoryCompleteness::FullNative);
        assert!(desktop.stable_native_id);
        assert!(!desktop.reads_messages);
        assert!(!desktop.can_restore);
        // 与命令行工具同源，但来源种类不同：CLI 经官方服务，桌面端经共用本地数据库。
        let cli = HistorySource::for_tool("opencode");
        assert_eq!(cli.kind, HistorySourceKind::Service);
        assert!(cli.can_restore);
        assert_ne!(desktop.kind, cli.kind);
    }

    #[test]
    fn no_source_reads_full_messages() {
        for tool in [
            "opencode",
            "opencode-desktop",
            "claude-code",
            "cursor",
            "trae",
            "trae-solo",
            "workbuddy",
        ] {
            assert!(
                !HistorySource::for_tool(tool).reads_messages,
                "{tool} 不应声称读取完整消息记录"
            );
        }
    }
}
