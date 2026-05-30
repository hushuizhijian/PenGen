import React from "react";
import { Form, Select, InputNumber, Slider, Card, Space, Typography } from "antd";
import { EditOutlined, FileTextOutlined, SaveOutlined } from "@ant-design/icons";
import { useSettingsStore } from "../../../stores/useSettingsStore";

const { Text } = Typography;

const WritingPrefsSection: React.FC = () => {
  const prefs = useSettingsStore((s) => s.settings.writing_prefs);
  const updateWritingPrefs = useSettingsStore((s) => s.updateWritingPrefs);

  return (
    <div>
      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <EditOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div style={{ flex: 1 }}>
            <Text strong>默认目标字数</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              新建项目时预设的论文总字数目标
            </Text>
            <InputNumber
              min={1000}
              max={100000}
              step={1000}
              value={prefs.default_target_words}
              onChange={(v) => v && updateWritingPrefs({ default_target_words: v })}
              style={{ width: "100%", marginTop: 8 }}
              addonAfter="字"
            />
          </div>
        </Space>
      </Card>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <FileTextOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div>
            <Text strong>默认引用格式</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              新建项目时的默认学术引用标准
            </Text>
            <Select
              value={prefs.default_citation_style}
              onChange={(v) => updateWritingPrefs({ default_citation_style: v })}
              style={{ width: 260, marginTop: 8 }}
              options={[
                { label: "GB/T 7714（国标）", value: "gb7714" },
                { label: "APA 7th（美国心理学会）", value: "apa" },
                { label: "MLA 9th（现代语言协会）", value: "mla" },
              ]}
            />
          </div>
        </Space>
      </Card>

      <Card size="small" style={{ marginBottom: 16 }}>
        <Space align="start">
          <EditOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div style={{ flex: 1, width: "100%" }}>
            <Text strong>引用密度</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              每千字的引用数量目标，影响自动驾驶写作策略
            </Text>
            <div style={{ display: "flex", alignItems: "center", gap: 8, marginTop: 8 }}>
              <Select
                value={prefs.citation_density}
                onChange={(v) => updateWritingPrefs({ citation_density: v })}
                style={{ width: 140 }}
                options={[
                  { label: "低密度", value: "low" },
                  { label: "中等密度", value: "medium" },
                  { label: "高密度", value: "high" },
                ]}
              />
              <Text type="secondary" style={{ fontSize: 12 }}>
                {prefs.citation_density === "low"
                  ? "约 3-5 条/千字"
                  : prefs.citation_density === "high"
                    ? "约 10+ 条/千字"
                    : "约 5-10 条/千字"}
              </Text>
            </div>
          </div>
        </Space>
      </Card>

      <Card size="small">
        <Space align="start">
          <SaveOutlined style={{ fontSize: 20, color: "#1677ff", marginTop: 4 }} />
          <div style={{ flex: 1, width: "100%" }}>
            <Text strong>自动保存间隔</Text>
            <Text type="secondary" style={{ display: "block", fontSize: 12 }}>
              编辑器自动保存内容到服务器的间隔时间
            </Text>
            <div style={{ display: "flex", alignItems: "center", gap: 16, marginTop: 8 }}>
              <Slider
                min={10}
                max={120}
                step={10}
                value={prefs.auto_save_interval}
                onChange={(v) => updateWritingPrefs({ auto_save_interval: v })}
                style={{ flex: 1 }}
                marks={{ 10: "10s", 30: "30s", 60: "1min", 120: "2min" }}
              />
            </div>
          </div>
        </Space>
      </Card>
    </div>
  );
};

export default WritingPrefsSection;