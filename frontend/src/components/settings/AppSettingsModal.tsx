import React from "react";
import { Modal, Tabs, Typography, Button, Space, App } from "antd";
import {
  SaveOutlined,
  CloseOutlined,
  SkinOutlined,
  EditOutlined,
  ThunderboltOutlined,
  ApiOutlined,
} from "@ant-design/icons";
import { useSettingsStore } from "../../stores/useSettingsStore";
import AppearanceSection from "./sections/AppearanceSection";
import WritingPrefsSection from "./sections/WritingPrefsSection";
import AutopilotSection from "./sections/AutopilotSection";
import LLMEngineSection from "./sections/LLMEngineSection";

const { Text } = Typography;

const TAB_ITEMS = [
  {
    key: "appearance",
    label: (
      <span>
        <SkinOutlined /> 外观 & 显示
      </span>
    ),
    children: <AppearanceSection />,
  },
  {
    key: "writing",
    label: (
      <span>
        <EditOutlined /> 写作偏好
      </span>
    ),
    children: <WritingPrefsSection />,
  },
  {
    key: "autopilot",
    label: (
      <span>
        <ThunderboltOutlined /> 全托管控制
      </span>
    ),
    children: <AutopilotSection />,
  },
  {
    key: "llm",
    label: (
      <span>
        <ApiOutlined /> 模型引擎
      </span>
    ),
    children: <LLMEngineSection />,
  },
];

const AppSettingsModal: React.FC = () => {
  const { message } = App.useApp();
  const open = useSettingsStore((s) => s.settingsOpen);
  const setOpen = useSettingsStore((s) => s.setSettingsOpen);
  const settings = useSettingsStore((s) => s.settings);

  const handleSave = async () => {
    try {
      const { saveSettings } = await import("../../api/settings");
      await saveSettings(settings);
      message.success("设置已保存");
      setOpen(false);
    } catch {
      message.error("保存失败");
    }
  };

  return (
    <Modal
      title={
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <span style={{ fontSize: 18 }}>⚙️</span>
          <span>应用设置</span>
          <Text type="secondary" style={{ fontSize: 12, marginLeft: 8 }}>
            配置写作环境与模型引擎
          </Text>
        </div>
      }
      open={open}
      onCancel={() => setOpen(false)}
      width={720}
      footer={
        <div style={{ display: "flex", justifyContent: "space-between" }}>
          <Button onClick={() => setOpen(false)} icon={<CloseOutlined />}>
            取消
          </Button>
          <Button type="primary" icon={<SaveOutlined />} onClick={handleSave}>
            保存设置
          </Button>
        </div>
      }
      destroyOnHidden={false}
    >
      <Tabs
        items={TAB_ITEMS}
        tabBarStyle={{ marginBottom: 24 }}
        style={{ minHeight: 360 }}
      />
    </Modal>
  );
};

export default AppSettingsModal;