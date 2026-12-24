import { describe, expect, it } from "vitest";
import { isJsonSafe, toJsonProps } from "./json";

describe("json 安全工具", () => {
  it("普通对象与函数对象的判定", () => {
    expect(isJsonSafe({ a: 1, b: ["x"] })).toBe(true);
    expect(isJsonSafe({ fn: () => 1 })).toBe(false);
    expect(isJsonSafe(NaN)).toBe(false);
  });

  it("toJsonProps 剥离非 JSON 值", () => {
    expect(toJsonProps({ ok: "1", bad: () => 2 })).toEqual({ ok: "1" });
    expect(toJsonProps(null)).toEqual({});
  });
});
