use std::net::IpAddr;

/// 服务配置，全部来自环境变量；密钥只存在于后端环境变量（禁区 1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// 监听地址（唯一公网入口）。
    pub addr: String,
    /// dsh agent 运行时地址；必须是回环地址（禁区 5：禁止暴露公网）。
    pub dsh_endpoint: Option<String>,
    /// LLM 服务 base url（开发期指向 `pnpm mock:llm`，测试禁打真实 API）。
    pub llm_base_url: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            addr: "0.0.0.0:8080".into(),
            dsh_endpoint: None,
            llm_base_url: "http://127.0.0.1:8777/v1".into(),
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let mut config = Self::default();
        if let Ok(addr) = std::env::var("SERVER_ADDR") {
            config.addr = addr;
        }
        if let Ok(dsh) = std::env::var("DSH_ENDPOINT") {
            if !dsh.is_empty() {
                config.dsh_endpoint = Some(dsh);
            }
        }
        if let Ok(llm) = std::env::var("LLM_BASE_URL") {
            config.llm_base_url = llm;
        }
        config.validate()?;
        Ok(config)
    }

    /// 校验关键安全约束（禁区 5）：dsh 只允许回环地址。
    /// 注：IPv6 建议使用 `localhost` 或 `[::1]` 形式的 IPv4 回环写法。
    pub fn validate(&self) -> Result<(), String> {
        if let Some(endpoint) = &self.dsh_endpoint {
            let host = endpoint
                .trim_start_matches("http://")
                .trim_start_matches("https://")
                .split('/')
                .next()
                .unwrap_or_default()
                .split(':')
                .next()
                .unwrap_or_default();
            let is_loopback = matches!(host.parse::<IpAddr>(), Ok(ip) if ip.is_loopback())
                || host.eq_ignore_ascii_case("localhost");
            if !is_loopback {
                return Err(format!("DSH_ENDPOINT 必须是回环地址（禁区 5），当前: {endpoint}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;

    #[test]
    fn accepts_loopback_dsh() {
        let config = Config {
            dsh_endpoint: Some("http://127.0.0.1:3100".into()),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn rejects_public_dsh() {
        let config = Config {
            dsh_endpoint: Some("http://203.0.113.7:3100".into()),
            ..Config::default()
        };
        assert!(config.validate().is_err());
    }
}
