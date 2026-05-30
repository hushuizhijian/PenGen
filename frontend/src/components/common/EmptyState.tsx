import React from "react";
import { Button, Empty } from "antd";

interface Props {
  icon?: React.ReactNode;
  title?: string;
  description?: string;
  actionText?: string;
  onAction?: () => void;
}

const EmptyState: React.FC<Props> = React.memo(({
  icon,
  title = "暂无数据",
  description = "",
  actionText,
  onAction,
}) => {
  return (
    <Empty
      image={icon || Empty.PRESENTED_IMAGE_SIMPLE}
      description={
        <div>
          <div style={{ fontSize: 16, fontWeight: 500, marginBottom: 4 }}>{title}</div>
          {description && <div style={{ color: "#999", fontSize: 13 }}>{description}</div>}
        </div>
      }
    >
      {actionText && onAction && (
        <Button type="primary" onClick={onAction}>
          {actionText}
        </Button>
      )}
    </Empty>
  );
});

export default EmptyState;