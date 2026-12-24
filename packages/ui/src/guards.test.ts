import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
  assertJsonSafe,
  isJsonSafe,
  listGenerativeComponents,
  resolveGenerativeComponent,
} from "./index";

describe("生成式 UI 注册表（禁区 7）", () => {
  it("内置组件已注册", () => {
    expect(listGenerativeComponents()).toContain("chat-message");
    expect(listGenerativeComponents()).toContain("source-card");
    expect(listGenerativeComponents()).toContain("discovery-card");
    expect(listGenerativeComponents()).toContain("progress-indicator");
  });

  it("未知组件必须报错（白名单渲染）", () => {
    expect(() =>
      resolveGenerativeComponent({ component: "eval-html", props: {} }),
    ).toThrow(/未知生成式 UI 组件/);
  });

  it("非 JSON props 必须被拒绝", () => {
    expect(isJsonSafe({ html: "<script>alert(1)</script>" })).toBe(true);
    expect(isJsonSafe({ fn: () => 1 })).toBe(false);
    expect(() => assertJsonSafe({ fn: () => 1 })).toThrow(/纯 JSON/);
  });

  it("全库禁止 dangerouslySetInnerHTML", () => {
    const srcDir = join(__dirname, "..", "src");
    const files = readdirSync(srcDir, { recursive: true }) as string[];
    // 只匹配“用法”（后跟 = : 或 {），文档注释中的提及不算违规；
    // 禁词拆开拼接，避免测试文件自身包含完整禁词导致自匹配。
    const forbidden = new RegExp(
      ["dangerouslySet", "InnerHTML"].join("") + "\\s*[:={]",
    );
    for (const file of files) {
      if (!file.endsWith(".ts") && !file.endsWith(".tsx")) continue;
      if (file.endsWith(".test.ts")) continue;
      const content = readFileSync(join(srcDir, file), "utf8");
      expect(content, `${file} 存在注入式渲染用法`).not.toMatch(forbidden);
    }
  });
});
