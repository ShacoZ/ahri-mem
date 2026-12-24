use thiserror::Error;

/// 脱敏管道的错误类型。规则 pattern 编译失败时在构造阶段直接报错（fail-fast），
/// 之后 `sanitize` 无错误路径，可在数据出口上无摩擦调用。
#[derive(Debug, Error)]
pub enum SanitizerError {
    /// 规则的 pattern 不是合法正则。
    #[error("规则 `{name}` 的 pattern 无法编译: {source}")]
    InvalidPattern {
        name: String,
        #[source]
        source: regex::Error,
    },
}
