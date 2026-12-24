import { ChatShell } from "@/components/ChatShell";
import { DiscoveriesPanel } from "@/components/DiscoveriesPanel";

export default function Home() {
  return (
    <main className="shell">
      <header className="header">
        <h1>个人知识库 Agent</h1>
        <p>
          脚手架开发模式：检索链路走 mock 数据，LLM 请先 <code>pnpm mock:llm</code>。
        </p>
      </header>
      <section className="grid">
        <ChatShell />
        <DiscoveriesPanel />
      </section>
    </main>
  );
}
