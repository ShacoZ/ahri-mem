import Link from "next/link";

export default function AdminDashboard() {
  return (
    <main className="shell">
      <h1>管理端</h1>
      <p>用户管理、入库状态、配额（脚手架占位，数据待接后端）。</p>
      <nav>
        <Link href="/users">用户管理</Link>
        {" · "}
        <Link href="/ingest">入库状态</Link>
      </nav>
    </main>
  );
}
