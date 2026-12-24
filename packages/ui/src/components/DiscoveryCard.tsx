import type { GenerativeProps } from "../registry";

/** 主动发现推送卡片（推送文案出库前必须经过后端脱敏，禁区 3）。 */
export function DiscoveryCard(props: GenerativeProps) {
  const title = typeof props.title === "string" ? props.title : "新发现";
  const summary = typeof props.summary === "string" ? props.summary : "";
  const tags = Array.isArray(props.tags)
    ? props.tags.filter((tag): tag is string => typeof tag === "string")
    : [];
  return (
    <div className="discovery-card">
      <strong>{title}</strong>
      <p>{summary}</p>
      <div className="discovery-card-tags">
        {tags.map((tag) => (
          <span key={tag} className="discovery-card-tag">
            {tag}
          </span>
        ))}
      </div>
    </div>
  );
}
