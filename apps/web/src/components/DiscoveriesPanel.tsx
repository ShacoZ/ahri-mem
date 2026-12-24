"use client";

import { useEffect, useState } from "react";
import { API_BASE } from "@/lib/client";

type ConnectionState = "connecting" | "open" | "closed" | "error";

export function DiscoveriesPanel() {
  const [state, setState] = useState<ConnectionState>("connecting");
  const [events, setEvents] = useState<string[]>([]);

  useEffect(() => {
    const source = new EventSource(`${API_BASE}/api/v1/discoveries/stream`);
    source.onopen = () => setState("open");
    source.onerror = () => setState((prev) => (prev === "open" ? "closed" : "error"));
    source.addEventListener("connected", (event) => {
      setEvents((prev) => [...prev, `[connected] ${(event as MessageEvent).data}`]);
    });
    return () => source.close();
  }, []);

  return (
    <aside className="panel">
      <h2>主动发现</h2>
      <p className={`status status-${state}`}>连接状态：{state}</p>
      {events.length === 0 && <p className="hint">尚无推送（流水线未接入，连接后显示服务端占位事件）。</p>}
      <ul>
        {events.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </aside>
  );
}
