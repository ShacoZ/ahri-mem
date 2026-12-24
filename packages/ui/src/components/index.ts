import { registerGenerativeComponent } from "../registry";
import { ChatMessage } from "./ChatMessage";
import { DiscoveryCard } from "./DiscoveryCard";
import { ProgressIndicator } from "./ProgressIndicator";
import { SourceCard } from "./SourceCard";

export { ChatMessage } from "./ChatMessage";
export { SourceCard } from "./SourceCard";
export { DiscoveryCard } from "./DiscoveryCard";
export { ProgressIndicator } from "./ProgressIndicator";

/** 注册内置生成式 UI 组件（id 与后端推送的 payload.component 对应）。 */
export function registerBuiltinComponents(): void {
  registerGenerativeComponent("chat-message", ChatMessage);
  registerGenerativeComponent("source-card", SourceCard);
  registerGenerativeComponent("discovery-card", DiscoveryCard);
  registerGenerativeComponent("progress-indicator", ProgressIndicator);
}
