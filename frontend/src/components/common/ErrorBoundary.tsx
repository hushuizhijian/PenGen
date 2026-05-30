import React from "react";
import { Button, Result } from "antd";

interface Props {
  message?: string;
  onRetry?: () => void;
}

const ErrorBoundaryFallback: React.FC<Props> = React.memo(({
  message = "页面加载出错，请刷新重试",
  onRetry,
}) => {
  return (
    <Result
      status="error"
      title="出错了"
      subTitle={message}
      extra={
        onRetry && (
          <Button type="primary" onClick={onRetry}>
            重试
          </Button>
        )
      }
    />
  );
});

export default ErrorBoundaryFallback;