/**
 * ahri-mem 记忆插件（dsh 插件）。
 *
 * 作用：在 dsh 的 agent loop 里自动打通 ahri-mem 记忆系统的「读」和「写」：
 *   - 读：agent/pre-step 时召回与当前提问相关的记忆，作为上下文消息注入本轮请求。
 *   - 写：turn/end 时落库原始对话，并用用户当前模型抽取事实/情景后调 ahri_ingest 入库。
 *
 * 依赖 dsh 0.3.x 的 API：
 *   - ctx.on('session/event', (session, event) => ...) 监听 turn/end 等会话事件
 *   - ctx.on('agent/pre-step', (payload, next) => ...) 在提交模型请求前注入上下文
 *   - ctx.llm.stream(GenerateOptions) 复用用户当前 provider/model 做单次抽取调用
 *   - ctx.tools.execute(...) 调用已挂载的 ahri-mem MCP 工具
 */

import type { Context } from '@deepseek-ai/cordis';

export const name = 'ahri-mem';

// 依赖 tools（调 MCP 工具）与 llm（调用户当前模型做事实抽取）。
export const inject = ['tools', 'llm'];

const EXTRACT_SYSTEM = `你是记忆事实抽取器。根据「用户问题 + 助手回答」提取值得长期记住的事实。
规则：
1. 只提取已确认的结论、用户偏好/身份/约束、明确决策和稳定执行结果；
2. 忽略助手的猜测、试错过程、对用户原话的复述、泛泛的通用知识；
3. 每条事实独立可读、一句一事、30字以内；
4. 给 1-3 个情景描述（用户在做什么/处于什么任务语境，20字以内）；
5. 只输出 JSON：{"facts": ["..."], "scenarios": ["..."]}，没有可记内容时 facts 为空数组。`;

export function apply(ctx: Context) {
  // —— 读：提交模型请求前召回相关记忆并注入上下文 ——
  ctx.on('agent/pre-step', async (payload: any, next: any) => {
    const decision = await next();
    try {
      if (decision?.kind !== 'enter' || payload.step !== 1) return decision;
      const question = userQuestionOf(payload.messages);
      if (!question) return decision;

      const sessionId: string = payload.agent.session.id;
      const hits: any = await callMem(ctx, 'ahri_recall', {
        session_id: sessionId,
        query: question,
        top_k: 5,
      });
      const memories: any[] = hits?.memories ?? [];
      if (memories.length === 0) return decision;

      const text =
        '以下是与当前问题相关的历史记忆，供参考：\n' +
        memories.map((m, i) => `${i + 1}. ${m.content}`).join('\n');
      const message = {
        id: (globalThis as any).crypto.randomUUID(),
        role: 'user',
        content: [{ type: 'text', text }],
        source: { kind: 'runtime-context', form: 'recall' },
      };
      return { ...decision, messages: [...decision.messages, message] };
    } catch (err) {
      console.error('[ahri-mem] 召回失败', err);
      return decision;
    }
  });

  // —— 写：每轮结束落库原文，并用用户当前模型抽取事实 ——
  ctx.on('session/event', (session: any, event: any) => {
    if (event.type !== 'turn/end') return;
    const kind = event.data?.reason?.kind;
    if (kind !== 'completed' && kind !== 'max-tokens') return;
    void handleTurnEnd(ctx, session, event.data.turn).catch((err) => {
      console.error('[ahri-mem] turn/end 处理失败', err);
    });
  });
}

async function handleTurnEnd(ctx: Context, session: any, turn: number): Promise<void> {
  const { question, answer } = collectTurnText(session, turn);

  // 落库原始对话（字面原文，不做摘要）
  if (question) {
    await callMem(ctx, 'ahri_add_message', {
      session_id: session.id,
      role: 'user',
      content: question,
    });
  }
  if (answer) {
    await callMem(ctx, 'ahri_add_message', {
      session_id: session.id,
      role: 'assistant',
      content: answer,
    });
  }

  if (!question || !answer) return;

  const route = session.requestHeader()?.config;
  if (!route?.provider || !route?.model) return;

  const input =
    `用户问题：${truncate(question, 2000)}\n\n` +
    `助手回答：${truncate(answer, 4000)}`;

  let text = '';
  let finished = false;
  for await (const chunk of ctx.llm.stream({
    provider: route.provider,
    model: route.model,
    system: EXTRACT_SYSTEM,
    messages: [{ role: 'user', content: [{ type: 'text', text: input }] }],
    temperature: 0,
    maxTokens: 800,
    sessionId: session.id,
    signal: AbortSignal.timeout(30_000),
  })) {
    if (chunk.type === 'text-delta') text += chunk.text;
    else if (chunk.type === 'finish') {
      finished = true;
      if (chunk.reason.kind === 'error' || chunk.reason.kind === 'aborted') {
        throw new Error(
          `事实抽取模型调用失败：${chunk.reason.kind} ${chunk.reason.failure?.code ?? ''}`,
        );
      }
    }
  }
  if (!finished) throw new Error('事实抽取没有收到 finish chunk');

  const parsed = parseJson(text);
  const facts: string[] = (parsed.facts ?? []).filter(
    (f: unknown): f is string => typeof f === 'string' && f.trim().length > 0,
  );
  const scenarios: string[] = (parsed.scenarios ?? []).filter(
    (s: unknown): s is string => typeof s === 'string' && s.trim().length > 0,
  );
  if (facts.length === 0) return;

  await callMem(ctx, 'ahri_ingest', {
    session_id: session.id,
    facts,
    scenarios,
  });
}

async function callMem(
  ctx: Context,
  tool: string,
  params: Record<string, unknown>,
): Promise<unknown> {
  const callId = (globalThis as any).crypto.randomUUID();
  const batch: any = await ctx.tools.execute({
    calls: [
      {
        type: 'tool-call',
        id: callId,
        name: `mcp__ahrimem__${tool}`,
        arguments: JSON.stringify(params),
      },
    ],
    signal: AbortSignal.timeout(30_000),
  });
  const settled =
    batch?.results?.find((r: any) => r.callId === callId) ?? batch?.results?.[0];
  const result = settled?.result;
  if (!result) throw new Error(`工具 ${tool} 没有返回结果`);
  if (result.isError) {
    const detail = textOf(result.content) || JSON.stringify(result.error ?? '');
    throw new Error(`工具 ${tool} 调用失败：${detail}`);
  }
  return parseToolResult(result.value, result.content);
}

function parseToolResult(value: unknown, content: unknown): unknown {
  if (typeof value === 'string') {
    try {
      return JSON.parse(value);
    } catch {
      return value;
    }
  }
  if (value && typeof value === 'object') return value;
  const text = textOf(content as any);
  if (text) {
    try {
      return JSON.parse(text);
    } catch {
      return text;
    }
  }
  return value ?? null;
}

/** 取本轮（turn/start 之后）的用户问题与最后一个助手回答文本。 */
function collectTurnText(session: any, turn: number): { question: string; answer: string } {
  const events: any[] = session.snapshotEvents();
  let start = 0;
  for (let i = events.length - 1; i >= 0; i--) {
    if (events[i].type === 'turn/start' && events[i].data?.turn === turn) {
      start = i;
      break;
    }
  }

  const userTexts: string[] = [];
  const assistantTexts: string[] = [];
  for (const e of events.slice(start)) {
    if (e.type === 'user/message' && e.data?.source?.kind === 'user') {
      const t = textOf(e.data.content);
      if (t) userTexts.push(t);
    } else if (e.type === 'assistant/message' && e.data?.turn === turn) {
      const t = textOf(e.data.message?.content);
      if (t) assistantTexts.push(t);
    }
  }
  return {
    question: userTexts.join('\n').trim(),
    answer: assistantTexts.at(-1)?.trim() ?? '',
  };
}

function userQuestionOf(messages: any[]): string {
  for (let i = messages.length - 1; i >= 0; i--) {
    const m = messages[i];
    if (m?.role === 'user' && m.source?.kind === 'user') {
      const t = textOf(m.content);
      if (t) return t;
    }
  }
  return '';
}

function textOf(content: readonly any[] | undefined): string {
  if (!Array.isArray(content)) return '';
  return content
    .filter((b) => b?.type === 'text' && typeof b.text === 'string')
    .map((b) => b.text)
    .join('\n')
    .trim();
}

function truncate(s: string, max: number): string {
  return s.length > max ? `${s.slice(0, max)}…` : s;
}

function parseJson(raw: string): any {
  const m = raw.match(/```(?:json)?\s*([\s\S]*?)\s*```/);
  return JSON.parse((m ? m[1] : raw).trim());
}
