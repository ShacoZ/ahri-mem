use crate::config::{RuleKind, SanitizerConfig};
use crate::error::SanitizerError;
use regex::Regex;

/// 一次命中的统计信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub rule_name: String,
    pub kind: RuleKind,
    pub count: usize,
}

/// 脱敏结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sanitized {
    pub text: String,
    pub hits: Vec<Hit>,
}

struct CompiledRule {
    name: String,
    kind: RuleKind,
    pattern: Regex,
    replacement: String,
}

/// 脱敏管道主体。构造时编译全部规则（编译失败直接报错），
/// 之后 `sanitize` 无错误路径。
pub struct Sanitizer {
    rules: Vec<CompiledRule>,
}

impl Sanitizer {
    pub fn new(config: SanitizerConfig) -> Result<Self, SanitizerError> {
        let mut rules = Vec::with_capacity(config.len());
        for rule in config {
            let pattern = Regex::new(&rule.pattern).map_err(|source| SanitizerError::InvalidPattern {
                name: rule.name.clone(),
                source,
            })?;
            rules.push(CompiledRule {
                name: rule.name,
                kind: rule.kind,
                pattern,
                replacement: rule.replacement,
            });
        }
        Ok(Self { rules })
    }

    /// 对文本依次执行全部规则，返回脱敏结果与命中统计。
    pub fn sanitize(&self, input: &str) -> Sanitized {
        let mut text = input.to_string();
        let mut hits = Vec::new();
        for rule in &self.rules {
            let count = rule.pattern.find_iter(&text).count();
            if count > 0 {
                text = rule
                    .pattern
                    .replace_all(&text, rule.replacement.as_str())
                    .into_owned();
                hits.push(Hit {
                    rule_name: rule.name.clone(),
                    kind: rule.kind,
                    count,
                });
            }
        }
        Sanitized { text, hits }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{default_config, Rule, RuleKind};
    use crate::pipeline::Sanitizer;

    #[test]
    fn masks_email_and_phone() {
        let sanitizer = Sanitizer::new(default_config()).unwrap();
        let out = sanitizer.sanitize("联系 alice@example.com 或 13800138000");
        assert!(!out.text.contains("alice@example.com"));
        assert!(!out.text.contains("13800138000"));
        assert!(out.text.contains("[email]"));
        assert!(out.text.contains("[phone]"));
        assert_eq!(out.hits.len(), 2);
    }

    #[test]
    fn keeps_clean_text_intact() {
        let sanitizer = Sanitizer::new(default_config()).unwrap();
        let out = sanitizer.sanitize("这是一段没有敏感信息的文字。");
        assert_eq!(out.text, "这是一段没有敏感信息的文字。");
        assert!(out.hits.is_empty());
    }

    #[test]
    fn masks_url_secret() {
        let sanitizer = Sanitizer::new(default_config()).unwrap();
        let out = sanitizer.sanitize("https://example.com/file?token=abc123XYZ");
        assert!(out.text.contains("token=[redacted]"));
        assert!(!out.text.contains("abc123XYZ"));
    }

    #[test]
    fn rejects_invalid_pattern() {
        let config = vec![Rule {
            name: "bad".into(),
            kind: RuleKind::Custom,
            pattern: "(".into(),
            replacement: "x".into(),
        }];
        assert!(Sanitizer::new(config).is_err());
    }
}
