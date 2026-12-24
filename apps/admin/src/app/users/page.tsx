import Link from "next/link";

export default function UsersPage() {
  return (
    <main className="shell">
      <h1>用户管理</h1>
      <p>
        <Link href="/">← 返回</Link>
      </p>
      <table className="table">
        <thead>
          <tr>
            <th>用户</th>
            <th>角色</th>
            <th>配额</th>
            <th>状态</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td>dev-user</td>
            <td>owner</td>
            <td>—</td>
            <td>占位数据（TODO：接后端）</td>
          </tr>
        </tbody>
      </table>
    </main>
  );
}
