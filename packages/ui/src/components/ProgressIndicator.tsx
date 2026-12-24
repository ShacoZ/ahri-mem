import type { GenerativeProps } from "../registry";

/** 入库进度指示器。 */
export function ProgressIndicator(props: GenerativeProps) {
  const label = typeof props.label === "string" ? props.label : "处理中";
  const percent = typeof props.percent === "number" ? Math.min(100, Math.max(0, props.percent)) : 0;
  return (
    <div className="progress-indicator">
      <span>{label}</span>
      <div className="progress-indicator-track">
        <div className="progress-indicator-bar" style={{ width: `${percent}%` }} />
      </div>
    </div>
  );
}
