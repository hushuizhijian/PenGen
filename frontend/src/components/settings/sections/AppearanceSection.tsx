import React from "react";
import { Form, Select, Slider, Switch, Space, Typography, Card, Divider } from "antd";
import { BulbOutlined, FontSizeOutlined, MenuFoldOutlined } from "@ant-design/icons";
import { useAppStore } from "../../../stores/useAppStore";
import { useSettingsStore } from "../../../stores/useSettingsStore";
import type { ThemeMode } from "../../../types";

const { Text } = Typography;

const AppearanceSection: React.FC = () => {
  const theme = useAppStore((s) => s.theme);
  const sidebarCollapsed = useAppStore((s) => s.sidebarCollapsed);
  const setTheme = useAppStore((s) => s.setTheme);
  const setSidebarCollapsed = useAppStore((s) => s.setSidebarCollapsed);
  const fontScale = useSettingsStore((s) => s.settings.appearance.font_scale);
  const updateAppearance = useSettingsStore((s) => s.updateAppearance);

  return (
    <div>
      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <BulbOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div>
            <Text strong>配色主题</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              选择界面亮色或暗色模式，实时生效
            </Text>
            <Select
              value={theme}
              onChange={(v) => setTheme(v as ThemeMode)}
              style={{ width: 200, marginTop: 8 }}
              options={[
                { label: "☀️ 亮色模式", value: "light" },
                { label: "🌙 暗色模式", value: "dark" },
              ]}
            />
          </div>
        </Space>
      </Card>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <FontSizeOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div style={{ flex: 1, width: "100%" }}>
            <Text strong>界面字号</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              调整整体界面的文字大小比例
            </Text>
            <div style={{ display: "flex", alignItems: "center", gap: 16, marginTop: 8 }}>
              <Slider
                min={0.8}
                max={1.5}
                step={0.1}
                value={fontScale}
                onChange={(v) => updateAppearance({ font_scale: v })}
                style={{ flex: 1 }}
                marks={{ 0.8: "小", 1: "标准", 1.2: "中", 1.5: "大" }}
              />
              <Text style={{ width: 40, textAlign: "right" }}>{(fontScale * 100).toFixed(0)}%</Text>
            </div>
          </div>
        </Space>
      </Card>

      <Card size="small">
        <Space align="start">
          <MenuFoldOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div>
            <Text strong>侧边栏默认状态</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              启动应用时默认折叠或展开左侧边栏
            </Text>
            <Switch
              checked={!sidebarCollapsed}
              onChange={(v) => {
                setSidebarCollapsed(!v);
                updateAppearance({ sidebar_collapsed: !v });
              }}
              checkedChildren="展开"
              unCheckedChildren="折叠"
              style={{ marginTop: 8 }}
            />
          </div>
        </Space>
      </Card>
    </div>
  );
};

export default AppearanceSection;