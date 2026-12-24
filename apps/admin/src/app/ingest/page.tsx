import { ProgressIndicator } from "@kb/ui";
import Link from "next/link";

export default function IngestPage() {
  return (
    <main className="shell">
      <h1>入库状态</h1>
      <p>
        <Link href="/">← 返回</Link>
      </p>
      <ProgressIndicator label="示例任务（占位数据，TODO：接后端）" percent={30} />
    </main>
  );
}
