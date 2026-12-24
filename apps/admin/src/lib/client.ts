import { createApiClient } from "@kb/api-client";

// 仅非敏感配置允许 NEXT_PUBLIC_（禁区 1：密钥永不进前端）
export const API_BASE = process.env.NEXT_PUBLIC_API_BASE ?? "http://127.0.0.1:8080";

export const apiClient = createApiClient(API_BASE);
