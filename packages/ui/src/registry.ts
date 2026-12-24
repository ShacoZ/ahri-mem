import type { ComponentType } from "react";

/**
 * 生成式 UI 铁律（禁区 7）：
 * 模型输出只能是“组件 id + JSON props”，通过白名单注册表渲染；
 * 绝不渲染模型输出的原始 HTML/JS，绝不使用 dangerouslySetInnerHTML。
 */

export type JsonPrimitive = string | number | boolean | null;
export type JsonValue = JsonPrimitive | JsonValue[] | { [key: string]: JsonValue };
export type GenerativeProps = Record<string, JsonValue>;

export interface GenerativePayload {
  /** 组件白名单 id，必须已注册。 */
  component: string;
  /** 纯 JSON props，渲染前必须通过 isJsonSafe 校验。 */
  props: GenerativeProps;
}

export type GenerativeComponent = ComponentType<GenerativeProps>;

const registry = new Map<string, GenerativeComponent>();

export function registerGenerativeComponent(id: string, component: GenerativeComponent): void {
  if (registry.has(id)) {
    throw new Error(`生成式 UI 组件重复注册: ${id}`);
  }
  registry.set(id, component);
}

export function listGenerativeComponents(): string[] {
  return [...registry.keys()].sort();
}

export function resolveGenerativeComponent(payload: GenerativePayload): GenerativeComponent {
  const component = registry.get(payload.component);
  if (!component) {
    const allowed = listGenerativeComponents().join(", ") || "无";
    throw new Error(`未知生成式 UI 组件: ${payload.component}（白名单: ${allowed}）`);
  }
  return component;
}

/** 校验任意值是否为纯 JSON（函数/undefined/BigInt 等一律拒绝）。 */
export function isJsonSafe(value: unknown): value is JsonValue {
  if (value === null || typeof value === "string" || typeof value === "boolean") {
    return true;
  }
  if (typeof value === "number") {
    return Number.isFinite(value);
  }
  if (Array.isArray(value)) {
    return value.every(isJsonSafe);
  }
  if (typeof value === "object") {
    return Object.values(value as Record<string, unknown>).every(isJsonSafe);
  }
  return false;
}

export function assertJsonSafe(value: unknown): asserts value is JsonValue {
  if (!isJsonSafe(value)) {
    throw new Error("生成式 UI props 必须是纯 JSON（禁止函数/undefined 等非 JSON 值）");
  }
}

/** 模型 payload → 校验 + 白名单解析 → 组件与安全 props。 */
export function prepareRender(payload: GenerativePayload): {
  Component: GenerativeComponent;
  props: GenerativeProps;
} {
  assertJsonSafe(payload.props);
  const Component = resolveGenerativeComponent(payload);
  return { Component, props: payload.props };
}
