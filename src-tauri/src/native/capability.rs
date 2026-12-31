//! 工具原生会话能力的唯一数据源。
//!
//! 一张表同时描述：能力矩阵（创建 / 枚举 / 恢复 / 原生标识 / 改名 / 删除）、
//! 存在性预检能力、历史会话来源说明、诊断文案与后端分发种类。
//! `capabilities_for`、`HistorySource::for_tool`、`SystemNativeBackend` 分发均从此表派生，
//! 避免不同调用路径对同一工具给出不一致的判断。

use super::history::{HistoryCompleteness, HistorySource, HistorySourceKind};
use super::{SessionCapabilities, Support};

/// 原生会话适配器种类（`None` 表示尚未实现适配器）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    OpenCode,
    OpenCodeDesktop,
    Claude,
    Cursor,
    Trae,
    TraeSolo,
    WorkBuddy,
}

/// 单个工具的能力描述（静态表条目）。
pub struct ToolCapability {
    pub tool_id: &'static str,
    pub backend: Option<BackendKind>,
    pub create: Support,
    pub list: Support,
    pub restore: Support,
    pub native_id: Support,
    pub rename_title: Support,
    pub delete: Support,
    /// 恢复 / 删除前是否具备可靠的原生会话存在性查询能力。
    pub can_verify_exists: bool,
    pub history_kind: HistorySourceKind,
    pub history_completeness: HistoryCompleteness,
    pub history_stable_native_id: bool,
    pub history_can_restore: bool,
    pub history_summary: &'static str,
    pub history_limitations: &'static str,
    pub notes: &'static str,
}

const UNVERIFIED_SUMMARY: &str = "尚未核实该工具的历史会话数据来源，未启用历史查询。";
const UNVERIFIED_LIMITATIONS: &str =
    "在核实来源与格式之前，不读取任何本地数据，也不展示推测性的会话记录。";
const UNVERIFIED_NOTES: &str = "尚未核实该工具是否提供原生会话接口，暂不启用相关操作。";

use Support::{NotVerified, Supported, Unsupported};

/// 全部内置工具的能力与历史来源（唯一数据源）。
pub static TABLE: &[ToolCapability] = &[
    ToolCapability {
        tool_id: "opencode",
        backend: Some(BackendKind::OpenCode),
        create: Supported,
        list: Supported,
        restore: Supported,
        native_id: Supported,
        rename_title: Supported,
        delete: Supported,
        can_verify_exists: true,
        history_kind: HistorySourceKind::Service,
        history_completeness: HistoryCompleteness::FullNative,
        history_stable_native_id: true,
        history_can_restore: true,
        history_summary:
            "OpenCode 官方 HTTP 服务（opencode serve）与 `session list` CLI；会话为完整原生会话。",
        history_limitations: "仅读取会话标识与标题，不读取对话正文。",
        notes: "已在 OpenCode 1.19.0 本机核实：经官方 HTTP 服务（opencode serve）创建 / 查询 / 删除会话与修改标题，经 `session list --format json` 枚举历史，经 `--session <id>` 恢复。会话接口依据服务自带的 OpenAPI 文档（`/doc`）在经典接口（`/session`）与 v2 接口（`/api/session`）之间据实选择，以兼容不同版本 / 连接模式；删除会话仅删除指定会话，不触碰其它会话。",
    },
    ToolCapability {
        tool_id: "claude-code",
        backend: Some(BackendKind::Claude),
        create: Supported,
        list: Supported,
        restore: Supported,
        native_id: Supported,
        rename_title: Unsupported,
        delete: Unsupported,
        can_verify_exists: false,
        history_kind: HistorySourceKind::TranscriptFile,
        history_completeness: HistoryCompleteness::FullNative,
        history_stable_native_id: true,
        history_can_restore: true,
        history_summary:
            "本地转录目录 `~/.claude/projects/`（可由 CLAUDE_CONFIG_DIR 覆盖），每个会话一个 JSONL 文件。",
        history_limitations:
            "仅读取元数据（sessionId / cwd / summary / timestamp）；不改名、不删除原生会话。",
        notes: "已在 Claude Code 2.1.301 本机端到端核实：以 `claude --session-id <uuid>` 绑定调用方生成的原生标识开新会话，以 `claude --resume <id>` 恢复既有会话（经 `-p --output-format json` 确认 session_id 一致）。历史会话枚举基于官方公开的本地转录目录（`~/.claude/projects/`，可由 `CLAUDE_CONFIG_DIR` 覆盖），每个会话一个 JSONL 文件；仅读取其元数据（sessionId / cwd / summary / timestamp），据权威的 `cwd` 字段归属项目，不解析任何消息内容。官方仍未提供对既有会话的命令行改名（`-n` 仅创建时可用）与删除接口，因此不启用标题同步与原生删除。",
    },
    ToolCapability {
        tool_id: "cursor",
        backend: Some(BackendKind::Cursor),
        create: Unsupported,
        list: Supported,
        restore: Unsupported,
        native_id: Supported,
        rename_title: Unsupported,
        delete: Unsupported,
        can_verify_exists: false,
        history_kind: HistorySourceKind::TranscriptFile,
        history_completeness: HistoryCompleteness::FullNative,
        history_stable_native_id: true,
        history_can_restore: false,
        history_summary:
            "Cursor 本地落盘的转录目录 `~/.cursor/projects/<工作区编码>/agent-transcripts/<会话id>/<会话id>.jsonl`。",
        history_limitations:
            "标题取自转录中的首条用户消息，属于展示标题而非原生标题；仅只读，无法创建或恢复会话。",
        notes: "Cursor 为桌面编辑器，未提供创建 / 恢复 / 改名 / 删除 AI 会话的命令行接口；仅支持以项目目录打开。历史会话以只读方式来自 Cursor 本地落盘的转录目录（`~/.cursor/projects/<工作区编码>/agent-transcripts/<会话id>/<会话id>.jsonl`），据目录编码正向归属当前项目，标题优先取转录中首条有效用户消息（清理截断），否则回退「会话 <短ID>」。不读写完整对话正文，也不写入任何记录。",
    },
    ToolCapability {
        tool_id: "trae",
        backend: Some(BackendKind::Trae),
        create: Unsupported,
        list: Supported,
        restore: Unsupported,
        native_id: Supported,
        rename_title: Unsupported,
        delete: Unsupported,
        can_verify_exists: false,
        history_kind: HistorySourceKind::MemorySummary,
        history_completeness: HistoryCompleteness::SummaryOnly,
        history_stable_native_id: true,
        history_can_restore: false,
        history_summary:
            "Trae CN 本地会话记忆 `~/.trae-cn/memory/projects/<项目编码>/<日期>/session_memory_<会话id>.jsonl`。",
        history_limitations: "仅为会话记忆摘要（标题取 intent），不是完整转录，也无法据此恢复。",
        notes: "Trae 为桌面 IDE，未提供创建 / 恢复 / 改名 / 删除 AI 会话的命令行接口；仅支持以项目目录打开。历史会话以只读方式来自 Trae CN 的本地会话记忆（`~/.trae-cn/memory/projects/<项目编码>/<日期>/session_memory_<会话id>.jsonl`，同一会话的多个日期快照会去重取最新），标题取记忆中的 `intent`。注意：该来源为会话记忆摘要而非完整转录，据此无法恢复会话。",
    },
    ToolCapability {
        tool_id: "trae-solo",
        backend: Some(BackendKind::TraeSolo),
        create: Unsupported,
        list: Unsupported,
        restore: Unsupported,
        native_id: Unsupported,
        rename_title: Unsupported,
        delete: Unsupported,
        can_verify_exists: false,
        history_kind: HistorySourceKind::SessionDatabase,
        history_completeness: HistoryCompleteness::None,
        history_stable_native_id: false,
        history_can_restore: false,
        history_summary:
            "TRAE SOLO 本地会话数据库 `%APPDATA%\\TRAE SOLO CN\\ModularData\\ai-agent\\database.db`。",
        history_limitations:
            "该数据库为加密格式（非明文 SQLite），无法只读解析，因此不提供历史会话枚举，也不读取其中任何数据。",
        notes: "TRAE SOLO 为独立于 Trae IDE 的桌面应用，未提供创建 / 恢复 / 改名 / 删除 AI 会话的命令行接口；仅支持以项目目录打开。其本地会话数据库（`%APPDATA%\\TRAE SOLO CN\\ModularData\\ai-agent\\database.db`）为加密格式，无法以只读方式解析，因此不提供历史会话枚举，也不读取其中任何数据。",
    },
    ToolCapability {
        tool_id: "workbuddy",
        backend: Some(BackendKind::WorkBuddy),
        create: Unsupported,
        list: Supported,
        restore: Unsupported,
        native_id: Supported,
        rename_title: Unsupported,
        delete: Unsupported,
        can_verify_exists: false,
        history_kind: HistorySourceKind::SessionDatabase,
        history_completeness: HistoryCompleteness::MetadataOnly,
        history_stable_native_id: true,
        history_can_restore: false,
        history_summary:
            "WorkBuddy 本地数据库 `~/.workbuddy/workbuddy.db` 的 `sessions` 表，按 `cwd` 归属当前项目。",
        history_limitations:
            "仅读取会话元数据（id / 标题 / 时间 / cwd）；数据库以只读方式打开，不修改 / 迁移 / 删除。",
        notes: "WorkBuddy 为桌面应用，未提供创建 / 恢复 / 改名 / 删除会话的接口；仅支持以项目目录启动。历史会话以只读方式来自其本地数据库 `~/.workbuddy/workbuddy.db` 的 `sessions` 表，按 `cwd` 字段归属当前项目，标题取 `custom_title` / `title`，时间取 `created_at` / `updated_at`；`~/.workbuddy/sessions/<pid>.json` 仅为运行中的守护进程状态，不作为会话历史。数据库全程只读，不修改 / 迁移 / 删除原始数据。",
    },
    ToolCapability {
        tool_id: "opencode-desktop",
        backend: Some(BackendKind::OpenCodeDesktop),
        create: Unsupported,
        list: Supported,
        restore: Unsupported,
        native_id: Supported,
        rename_title: Unsupported,
        delete: Unsupported,
        can_verify_exists: false,
        history_kind: HistorySourceKind::SessionDatabase,
        history_completeness: HistoryCompleteness::FullNative,
        history_stable_native_id: true,
        history_can_restore: false,
        history_summary:
            "与 OpenCode 命令行工具共用同一份本地会话数据库 `~/.local/share/opencode/opencode.db`（表 `session`）；以只读方式枚举会话元数据（id / 标题 / 目录 / 时间），排除已归档会话。",
        history_limitations: "仅读取会话元数据，不读取对话正文。桌面应用内嵌的本地服务仅监听随机回环端口并使用随机生成的密码（Basic 认证、来源限于应用自身），外部进程无法连接，因此不提供创建 / 恢复 / 改名 / 删除，也不写入 / 迁移 / 删除任何数据。",
        notes: "OpenCode 桌面应用是图形界面外壳，内部运行与 `opencode` 命令行工具相同的 OpenCode 服务内核，并共用同一份本地会话存储（`%USERPROFILE%\\.local\\share\\opencode\\opencode.db`，SQLite；会话表 `session`）。因此其历史会话与命令行工具同源：以只读方式直接查询该数据库，据 `directory` 字段归属当前项目、排除已归档会话，标题取自 `title`。桌面应用内嵌的本地服务仅监听随机回环端口并使用每次启动随机生成的密码（Basic 认证、来源限于应用自身），外部进程无法连接；其可执行文件为图形程序，不能作为无头服务启动。故不提供创建 / 恢复 / 改名 / 删除能力，也不写入任何数据。",
    },
    ToolCapability {
        tool_id: "codex-cli",
        backend: None,
        create: NotVerified,
        list: NotVerified,
        restore: NotVerified,
        native_id: NotVerified,
        rename_title: NotVerified,
        delete: NotVerified,
        can_verify_exists: false,
        history_kind: HistorySourceKind::None,
        history_completeness: HistoryCompleteness::None,
        history_stable_native_id: false,
        history_can_restore: false,
        history_summary: UNVERIFIED_SUMMARY,
        history_limitations: UNVERIFIED_LIMITATIONS,
        notes: UNVERIFIED_NOTES,
    },
];

/// 查找某个工具的能力条目。
pub fn entry(tool_id: &str) -> Option<&'static ToolCapability> {
    TABLE.iter().find(|entry| entry.tool_id == tool_id)
}

pub fn backend_kind(tool_id: &str) -> Option<BackendKind> {
    entry(tool_id).and_then(|entry| entry.backend)
}

pub fn can_verify_exists(tool_id: &str) -> bool {
    entry(tool_id)
        .map(|entry| entry.can_verify_exists)
        .unwrap_or(false)
}

/// 由唯一表派生历史来源描述；未列入的工具一律为「尚未核实」。
pub fn history_source_for(tool_id: &str) -> HistorySource {
    match entry(tool_id) {
        Some(entry) => HistorySource {
            kind: entry.history_kind,
            completeness: entry.history_completeness,
            stable_native_id: entry.history_stable_native_id,
            reads_messages: false,
            can_restore: entry.history_can_restore,
            summary: entry.history_summary.to_string(),
            limitations: entry.history_limitations.to_string(),
        },
        None => HistorySource {
            kind: HistorySourceKind::None,
            completeness: HistoryCompleteness::None,
            stable_native_id: false,
            reads_messages: false,
            can_restore: false,
            summary: UNVERIFIED_SUMMARY.to_string(),
            limitations: UNVERIFIED_LIMITATIONS.to_string(),
        },
    }
}

/// 由唯一表派生原生会话能力矩阵。
pub fn capabilities_for(tool_id: &str) -> SessionCapabilities {
    match entry(tool_id) {
        Some(entry) => SessionCapabilities {
            tool_id: tool_id.to_string(),
            create: entry.create,
            list: entry.list,
            restore: entry.restore,
            native_id: entry.native_id,
            rename_title: entry.rename_title,
            delete: entry.delete,
            history: history_source_for(tool_id),
            notes: entry.notes.to_string(),
        },
        None => SessionCapabilities {
            tool_id: tool_id.to_string(),
            create: NotVerified,
            list: NotVerified,
            restore: NotVerified,
            native_id: NotVerified,
            rename_title: NotVerified,
            delete: NotVerified,
            history: history_source_for(tool_id),
            notes: UNVERIFIED_NOTES.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::catalog;

    #[test]
    fn table_covers_every_catalog_tool_and_nothing_else() {
        for definition in catalog::all() {
            assert!(
                entry(definition.id).is_some(),
                "catalog 工具 {} 缺少能力表条目",
                definition.id
            );
        }
        for entry in TABLE {
            assert!(
                catalog::find(entry.tool_id).is_some(),
                "能力表条目 {} 不在 catalog 中",
                entry.tool_id
            );
        }
    }

    #[test]
    fn history_and_capabilities_share_the_same_table() {
        for entry in TABLE {
            let history = history_source_for(entry.tool_id);
            assert_eq!(history.kind, entry.history_kind);
            assert_eq!(history.can_restore, entry.history_can_restore);
            let caps = capabilities_for(entry.tool_id);
            assert_eq!(caps.create, entry.create);
            assert_eq!(caps.history.kind, history.kind);
            assert!(!caps.history.reads_messages);
        }
        // 未知工具回退为未核实，且不声称任何能力。
        let unknown = capabilities_for("not-a-tool");
        assert_eq!(unknown.create, NotVerified);
        assert_eq!(unknown.list, NotVerified);
        assert_eq!(unknown.history.kind, HistorySourceKind::None);
    }
}
