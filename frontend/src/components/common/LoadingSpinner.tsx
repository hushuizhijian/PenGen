import React from "react";
import { Spin } from "antd";

interface Props {
  tip?: string;
  fullScreen?: boolean;
}

const LoadingSpinner: React.FC<Props> = React.memo(({ tip = "加载中...", fullScreen = false }) => {
  const style: React.CSSProperties = fullScreen
    ? {
        display: "flex",
        justifyContent: "center",
        alignItems: "center",
        minHeight: "50vh",
      }
    : {
        display: "flex",
        justifyContent: "center",
        padding: "48px 0",
      };

  return (
    <div style={style}>
      <Spin tip={tip} size="large">
        <div style={{ padding: 50 }} />
      </Spin>
    </div>
  );
});

export default LoadingSpinner;