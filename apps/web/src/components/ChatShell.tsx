"use client";

import { ChatMessage, prepareRender } from "@kb/ui";
import { useRef, useState } from "react";

interface Message {
  id: string;
  role: "user" | "assistant";
  content: string;
}

export function ChatShell() {
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState("");
  const [busy, setBusy] = useState(false);
  const idRef = useRef(0);

  function submit() {
    const text = input.trim();
    if (!text || busy) return;
    const userMessage: Message = { id: `m${idRef.current++}`, role: "user", content: text };
    setMessages((prev) => [...prev, userMessage]);
    setInput("");
    setBusy(true);
    // TODO: 通过 @kb/api-client 调 POST /api/v1/query（双轨：简单问题直调 LLM，复杂问题转 dsh）。
    // 当前为开发模式 mock：助手回复也走“组件注册表 + JSON props”渲染（禁区 7）。
    window.setTimeout(() => {
      const assistantMessage: Message = {
        id: `m${idRef.current++}`,
        role: "assistant",
        content:
          "开发模式 mock 回答（TODO：接入后端 /api/v1/query；复杂问题将转 dsh agentic 循环）。",
      };
      setMessages((prev) => [...prev, assistantMessage]);
      setBusy(false);
    }, 300);
  }

  return (
    <div className="chat">
      <div className="chat-scroll">
        {messages.length === 0 && <p className="hint">从一条问题开始（检索与回答尚未接入后端）。</p>}
        {messages.map((message) =>
          message.role === "user" ? (
            <ChatMessage key={message.id} role="user" content={message.content} />
          ) : (
            <AssistantMessage key={message.id} content={message.content} />
          ),
        )}
        {busy && <p className="hint">思考中…</p>}
      </div>
      <form
        className="chat-input"
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        <input
          value={input}
          onChange={(event) => setInput(event.target.value)}
          placeholder="问点资料库里的东西…"
        />
        <button type="submit" disabled={busy}>
          发送
        </button>
      </form>
    </div>
  );
}

function AssistantMessage({ content }: { content: string }) {
  // 模型输出必须经白名单注册表 + 纯 JSON props 渲染（禁区 7）。
  const { Component, props } = prepareRender({
    component: "chat-message",
    props: { role: "assistant", content },
  });
  return <Component {...props} />;
}
