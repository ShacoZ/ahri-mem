/**
 * cordis 类型占位声明。
 *
 * ⚠️ 这里是「骨架占位」，不是 dsh 的真实类型：
 *   - 真实的 cordis 类型来自 dsh 运行时，包名可能是 `@deepseek-ai/cordis`（dsh 内部别名）
 *     或独立的 `cordis`（Koishi 生态的通用框架包），按你实际安装的 dsh 版本二选一。
 *   - 下面列的方法（on / tools / llm / effect）只是本插件用到的子集，签名是示意，
 *     落地前请以 dsh 实际暴露的 Context 类型为准，替换掉本文件。
 */
declare module '@deepseek-ai/cordis' {
  export interface Context {
    /** 订阅一个事件；handler 在事件发生时被调用（无需模型主动请求）。 */
    on(event: string, handler: (payload: any, next?: (payload?: any) => any) => any): void;
    /** 工具注册表：register 注册新工具，execute 批量调用已注册的工具（含 mcp__* 工具）。 */
    tools: {
      register(tool: unknown): void;
      execute(input: {
        calls: readonly {
          type: 'tool-call';
          id: string;
          name: string;
          arguments: string;
        }[];
        signal: AbortSignal;
      }): Promise<{
        results: readonly {
          callId: string;
          result:
            | { isError: false; value: unknown; content?: readonly any[] }
            | { isError: true; error?: unknown; content?: readonly any[] };
        }[];
      }>;
    };
    /** 模型调用服务：stream 走用户当前配置的 provider/model 做单次调用。 */
    llm: {
      stream(options: Record<string, unknown>): AsyncIterable<any>;
    };
    /** 注册副作用清理：返回的 disposer 在插件卸载时执行。 */
    effect(effectFn: () => (() => void) | void): void;
  }
}
