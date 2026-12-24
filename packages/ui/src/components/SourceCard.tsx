import type { GenerativeProps } from "../registry";

/** 检索命中来源卡片（出库文本必须已经过后端脱敏，禁区 3）。 */
export function SourceCard(props: GenerativeProps) {
  const title = typeof props.title === "string" ? props.title : "未命名来源";
  const snippet = typeof props.snippet === "string" ? props.snippet : "";
  const score = typeof props.score === "number" ? props.score : 0;
  return (
    <div className="source-card">
      <div className="source-card-head">
        <strong>{title}</strong>
        <span className="source-card-score">{(score * 100).toFixed(0)}%</span>
      </div>
      <p>{snippet}</p>
    </div>
  );
}
