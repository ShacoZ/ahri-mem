#!/usr/bin/env node
/**
 * 本地 mock LLM（OpenAI 兼容子集）：
 *   POST /v1/chat/completions（stream 与非 stream）
 *   POST /v1/embeddings
 *   GET  /v1/models、/healthz
 * 环境变量：MOCK_LLM_PORT(默认 8777) MOCK_LLM_MODEL(默认 mock-llm) MOCK_EMBED_DIM(默认 16)
 * 禁区 9：测试 LLM 调用一律走本服务，禁止打真实模型 API。
 */
import http from "node:http";

const PORT = Number(process.env.MOCK_LLM_PORT ?? 8777);
const MODEL = process.env.MOCK_LLM_MODEL ?? "mock-llm";
const EMBED_DIM = Number(process.env.MOCK_EMBED_DIM ?? 16);

function json(res, status, body) {
  res.writeHead(status, {
    "content-type": "application/json; charset=utf-8",
    "access-control-allow-origin": "*",
  });
  res.end(JSON.stringify(body));
}

function sse(res, payload) {
  res.writeHead(200, {
    "content-type": "text/event-stream; charset=utf-8",
    "cache-control": "no-cache",
    "access-control-allow-origin": "*",
    connection: "keep-alive",
  });
  res.write(`data: ${JSON.stringify(payload)}\n\n`);
}

function hashSeed(text) {
  let hash = 2166136261;
  for (let i = 0; i < text.length; i++) {
    hash ^= text.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

function deterministicVector(text) {
  const seed = hashSeed(text);
  let state = seed;
  const vector = [];
  for (let i = 0; i < EMBED_DIM; i++) {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    vector.push((state / 4294967296) * 2 - 1);
  }
  const norm = Math.sqrt(vector.reduce((sum, value) => sum + value * value, 0)) || 1;
  return vector.map((value) => Number((value / norm).toFixed(6)));
}

async function readBody(req) {
  const chunks = [];
  for await (const chunk of req) {
    chunks.push(chunk);
  }
  return Buffer.concat(chunks).toString("utf8");
}

function userQuestion(messages) {
  if (!Array.isArray(messages)) return "";
  return messages
    .filter((message) => message?.role === "user")
    .map((message) => String(message.content ?? ""))
    .join(" ");
}

function timestamp() {
  return Math.floor(Date.now() / 1000);
}

function chunkPayload(delta, finishReason) {
  return {
    id: "chatcmpl-mock",
    object: "chat.completion.chunk",
    created: timestamp(),
    model: MODEL,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  };
}

async function handleChat(body, res) {
  const question = userQuestion(body.messages);
  const answer = `mock 回答：我收到了你的问题（${question.slice(0, 80)}），这是本地 mock LLM，请勿在生产使用。`;
  if (body.stream) {
    sse(res, chunkPayload({ role: "assistant" }, null));
    for (let i = 0; i < answer.length; i += 8) {
      sse(res, chunkPayload({ content: answer.slice(i, i + 8) }, null));
    }
    sse(res, chunkPayload({}, "stop"));
    res.write("data: [DONE]\n\n", () => res.end());
    return;
  }
  json(res, 200, {
    id: "chatcmpl-mock",
    object: "chat.completion",
    created: timestamp(),
    model: MODEL,
    choices: [{ index: 0, message: { role: "assistant", content: answer }, finish_reason: "stop" }],
    usage: { prompt_tokens: 10, completion_tokens: 20, total_tokens: 30 },
  });
}

async function handleEmbeddings(body, res) {
  const inputs =
    typeof body.input === "string" ? [body.input] : Array.isArray(body.input) ? body.input : [];
  const data = inputs.map((text, index) => ({
    object: "embedding",
    index,
    embedding: deterministicVector(String(text)),
  }));
  json(res, 200, { object: "list", model: MODEL, data });
}

const server = http.createServer(async (req, res) => {
  try {
    console.log(`[mock-llm] ${req.method} ${req.url}`);
    const url = new URL(req.url, `http://${req.headers.host}`);
    if (req.method === "OPTIONS") {
      res.writeHead(204, {
        "access-control-allow-origin": "*",
        "access-control-allow-headers": "content-type, authorization",
        "access-control-allow-methods": "GET, POST, OPTIONS",
      });
      res.end();
      return;
    }
    if (req.method === "GET" && url.pathname === "/healthz") {
      return json(res, 200, { status: "ok", model: MODEL });
    }
    if (req.method === "GET" && url.pathname === "/v1/models") {
      return json(res, 200, {
        object: "list",
        data: [{ id: MODEL, object: "model", owned_by: "mock" }],
      });
    }
    if (req.method === "POST" && url.pathname === "/v1/chat/completions") {
      let body;
      try {
        body = JSON.parse((await readBody(req)) || "{}");
      } catch {
        return json(res, 400, { error: { message: "invalid json" } });
      }
      return handleChat(body, res);
    }
    if (req.method === "POST" && url.pathname === "/v1/embeddings") {
      let body;
      try {
        body = JSON.parse((await readBody(req)) || "{}");
      } catch {
        return json(res, 400, { error: { message: "invalid json" } });
      }
      return handleEmbeddings(body, res);
    }
    json(res, 404, { error: { message: `unknown route: ${req.method} ${url.pathname}` } });
  } catch (err) {
    json(res, 500, { error: { message: String(err) } });
  }
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`[mock-llm] listening on http://127.0.0.1:${PORT} (model=${MODEL}, embed_dim=${EMBED_DIM})`);
});
