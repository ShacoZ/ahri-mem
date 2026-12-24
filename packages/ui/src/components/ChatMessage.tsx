import type { GenerativeProps } from "../registry";

/** 会话消息：模型输出只允许结构化 props，React 默认转义文本，绝不注入 HTML。 */
export function ChatMessage(props: GenerativeProps) {
  const role = props.role === "user" ? "user" : "assistant";
  const content = typeof props.content === "string" ? props.content : "";
  return (
    <div className={`chat-message chat-message-${role}`}>
      <span className="chat-message-role">{role === "user" ? "我" : "助手"}</span>
      <p>{content}</p>
    </div>
  );
}
