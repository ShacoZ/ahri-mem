/**
 * @generated —— 由 `pnpm gen:api-client` 从 Rust OpenAPI 契约生成，禁止手改（禁区 2）。
 * 改契约 = 改 Rust API → 重新生成。
 */
import createClient from "openapi-fetch";
import type { paths } from "./schema";

export type ApiPaths = paths;

/** 按 baseUrl 创建类型安全的 API 客户端。 */
export function createApiClient(baseUrl: string) {
  return createClient<paths>({ baseUrl });
}

/** 开发默认值：Rust 后端本地地址（非敏感，可被 NEXT_PUBLIC_API_BASE 覆盖）。 */
const DEFAULT_BASE_URL = "http://127.0.0.1:8080";

export const apiClient = createApiClient(DEFAULT_BASE_URL);
