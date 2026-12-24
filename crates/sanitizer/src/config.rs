use serde::{Deserialize, Serialize};

/// 规则类别：用于统计与审计命中来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleKind {
    /// 个人信息（邮箱、电话、证件号等）。
    Pii,
    /// 密钥/凭证（API key、token 等）。
    Secret,
    /// 业务自定义规则。
    Custom,
}

/// 一条脱敏规则。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub name: String,
    pub kind: RuleKind,
    pub pattern: String,
    pub replacement: String,
}

/// 规则集合，按声明顺序依次执行。
pub type SanitizerConfig = Vec<Rule>;

/// 内置默认规则：邮箱、中国大陆手机号、18 位身份证号、常见密钥形态、URL 中的敏感参数。
pub fn default_config() -> SanitizerConfig {
    vec![
        Rule {
            name: "email".into(),
            kind: RuleKind::Pii,
            pattern: r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}".into(),
            replacement: "[email]".into(),
        },
        Rule {
            name: "cn-phone".into(),
            kind: RuleKind::Pii,
            pattern: r"\b1[3-9]\d{9}\b".into(),
            replacement: "[phone]".into(),
        },
        Rule {
            name: "cn-id-card".into(),
            kind: RuleKind::Pii,
            pattern: r"\b\d{17}[\dXx]\b".into(),
            replacement: "[id-card]".into(),
        },
        Rule {
            name: "api-key".into(),
            kind: RuleKind::Secret,
            pattern: r"\b(?:sk|pk|ak)-[A-Za-z0-9]{16,}\b".into(),
            replacement: "[secret]".into(),
        },
        Rule {
            name: "url-secret".into(),
            kind: RuleKind::Secret,
            pattern: r"(?i)\b(token|key|secret|password|signature)=[^&\s]+".into(),
            replacement: "$1=[redacted]".into(),
        },
    ]
}
