import React from "react";
import { InputNumber, Switch, Card, Space, Typography, Slider } from "antd";
import {
  ThunderboltOutlined,
  SafetyCertificateOutlined,
  AlertOutlined,
  ExperimentOutlined,
} from "@ant-design/icons";
import { useSettingsStore } from "../../../stores/useSettingsStore";

const { Text } = Typography;

const AutopilotSection: React.FC = () => {
  const config = useSettingsStore((s) => s.settings.autopilot);
  const updateAutopilot = useSettingsStore((s) => s.updateAutopilot);

  return (
    <div>
      <Text type="secondary" style={{ display: "block", marginBottom: 16, fontSize: 13 }}>
        以下参数控制自动驾驶守护进程的行为边界，影响写作质量和系统安全
      </Text>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <ExperimentOutlined style={{ fontSize: 20, color: "#fa8c16", marginTop: 4 }} />
          <div style={{ flex: 1, width: "100%" }}>
            <Text strong>最大重试次数</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              单节审阅不通过时的最大自动重写次数
            </Text>
            <div style={{ display: "flex", alignItems: "center", gap: 16, marginTop: 8 }}>
              <InputNumber
                min={1}
                max={10}
                value={config.max_retry_count}
                onChange={(v) => v && updateAutopilot({ max_retry_count: v })}
                style={{ width: 100 }}
              />
              <Text type="secondary" style={{ fontSize: 12 }}>
                {config.max_retry_count >= 5
                  ? "宽容模式：允许更多次修正尝试"
                  : "严格模式：快速失败以节省 Token"}
              </Text>
            </div>
          </div>
        </Space>
      </Card>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <SafetyCertificateOutlined style={{ fontSize: 20, color: "#52c41a", marginTop: 4 }} />
          <div style={{ flex: 1, width: "100%" }}>
            <Text strong>审阅质量闸门</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              质量评分低于此阈值时触发自动重写，范围 50-95 分
            </Text>
            <div style={{ display: "flex", alignItems: "center", gap: 16, marginTop: 8 }}>
              <Slider
                min={50}
                max={95}
                step={5}
                value={config.review_threshold}
                onChange={(v) => updateAutopilot({ review_threshold: v })}
                style={{ flex: 1 }}
                marks={{ 50: "宽松", 75: "标准", 95: "严格" }}
              />
              <Text style={{ width: 40, textAlign: "right", fontWeight: 600 }}>
                {config.review_threshold}
              </Text>
            </div>
          </div>
        </Space>
      </Card>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <AlertOutlined style={{ fontSize: 20, color: "#ff4d4f", marginTop: 4 }} />
          <div style={{ flex: 1 }}>
            <Text strong>熔断保护阈值</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              连续失败达到此次数后自动暂停，防止无限消耗 Token
            </Text>
            <InputNumber
              min={1}
              max={20}
              value={config.circuit_breaker_limit}
              onChange={(v) => v && updateAutopilot({ circuit_breaker_limit: v })}
              style={{ width: 100, marginTop: 8 }}
              addonAfter="次连续失败"
            />
          </div>
        </Space>
      </Card>

      <Card size="small">
        <Space align="start">
          <ThunderboltOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div>
            <Text strong>自动审阅</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              启用后每节写作完成后自动进行质量审阅
            </Text>
            <Switch
              checked={config.enable_auto_review}
              onChange={(v) => updateAutopilot({ enable_auto_review: v })}
              checkedChildren="已启用"
              unCheckedChildren="已关闭"
              style={{ marginTop: 8 }}
            />
          </div>
        </Space>
      </Card>
    </div>
  );
};

export default AutopilotSection;