/// 会话上下文：由服务端从认证会话解析后注入，绝不通过工具参数传递（禁区 4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSession {
    /// 当前用户 id（来自服务端会话绑定；行级过滤写死在数据层）。
    pub user_id: String,
    /// 租户 id（可选，多租户部署时使用）。
    pub tenant_id: Option<String>,
}
