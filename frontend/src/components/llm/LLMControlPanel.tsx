import React, { useState, useEffect, useCallback } from "react";
import {
  Drawer,
  Button,
  Card,
  Space,
  Typography,
  Tag,
  Input,
  Select,
  Modal,
  Form,
  message,
  Divider,
  Popconfirm,
  Descriptions,
} from "antd";
import {
  ApiOutlined,
  PlusOutlined,
  ThunderboltOutlined,
  CheckCircleOutlined,
  CloseCircleOutlined,
  DeleteOutlined,
  RobotOutlined,
  SettingOutlined,
} from "@ant-design/icons";
import { LLM_PRESETS, type LLMProfile } from "../../types";
import { getLLMConfig, saveLLMConfig, testLLMConnection } from "../../api/llm";

const { Text, Title } = Typography;
const { TextArea } = Input;

function genId() {
  return "llm_" + Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
}

interface Props {
  open: boolean;
  onClose: () => void;
}

const LLMControlPanel: React.FC<Props> = ({ open, onClose }) => {
  const [localProfiles, setLocalProfiles] = useState<LLMProfile[]>([]);
  const [activeId, setActiveId] = useState("");
  const [addOpen, setAddOpen] = useState(false);
  const [testOpen, setTestOpen] = useState(false);
  const [testProfileId, setTestProfileId] = useState("");
  const [testPrompt, setTestPrompt] = useState("Bonjour! 请用中文回复一个简短的问候。");
  const [testResult, setTestResult] = useState("");
  const [testLoading, setTestLoading] = useState(false);
  const [form] = Form.useForm();

  // 从后端加载配置
  useEffect(() => {
    if (!open) return;
    getLLMConfig()
      .then((data) => {
        const profiles = data.config.profiles || [];
        setLocalProfiles(profiles);
        setActiveId(data.config.active_profile_id || "");
      })
      .catch(() => {
        // 后端不可用时静默降级
      });
  }, [open]);

  // 同步配置到后端
  const syncToBackend = useCallback(
    (profiles: LLMProfile[], aid: string) => {
      saveLLMConfig({
        profiles,
        active_profile_id: aid,
        default_model: profiles.find((p) => p.id === aid)?.model || "",
      }).catch(() => {});
    },
    []
  );

  const sync = (p: LLMProfile[], aid: string) => {
    setLocalProfiles([...p]);
    setActiveId(aid);
    syncToBackend(p, aid);
  };

  // 导入厂商预设
  const handleImportPreset = (presetKey: string) => {
    const preset = LLM_PRESETS.find((p) => p.key === presetKey);
    if (!preset) return;

    const id = genId();
    const profile: LLMProfile = {
      id,
      name: preset.label,
      provider: presetKey,
      api_key: "",
      base_url: preset.default_base_url || "",
      model: preset.default_model || "",
      temperature: 0.7,
      max_tokens: 8192,
      is_active: localProfiles.length === 0,
    };
    const next = [...localProfiles, profile];
    const aid = profile.is_active ? id : activeId;
    sync(next, aid);
    message.success(`已导入 ${preset.label} 预设`);
  };

  const handleAdd = () => {
    const vals = form.getFieldsValue();
    const id = genId();
    const profile: LLMProfile = {
      id,
      name: vals.name || "新配置",
      provider: vals.provider || "custom",
      api_key: vals.api_key || "",
      base_url: vals.base_url || "",
      model: vals.model || "",
      temperature: vals.temperature ?? 0.7,
      max_tokens: vals.max_tokens ?? 8192,
      is_active: localProfiles.length === 0,
    };
    const next = [...localProfiles, profile];
    const aid = profile.is_active ? id : activeId;
    sync(next, aid);
    setAddOpen(false);
    form.resetFields();
    message.success("配置已添加");
  };

  const handleDelete = (id: string) => {
    const next = localProfiles.filter((p) => p.id !== id);
    const aid = activeId === id && next.length > 0 ? next[0].id : activeId === id ? "" : activeId;
    sync(next, aid);
  };

  const handleSetActive = (id: string) => {
    const next = localProfiles.map((p) => ({ ...p, is_active: p.id === id }));
    sync(next, id);
  };

  const handleTest = async () => {
    const profile = localProfiles.find((p) => p.id === testProfileId);
    if (!profile) {
      message.error("未找到测试档案");
      return;
    }
    if (!profile.api_key) {
      message.warning("请先填写 API Key");
      return;
    }
    setTestLoading(true);
    setTestResult("");
    try {
      const res = await testLLMConnection(
        profile.api_key,
        profile.base_url,
        profile.model,
        testPrompt
      );
      setTestResult(res.response || "无响应内容");
      message.success(
        res.token_usage
          ? `测试成功 (${res.token_usage.total_tokens} tokens)`
          : "测试成功"
      );
    } catch (e: any) {
      const errMsg = e?.response?.data?.message || e?.message || "连接失败";
      setTestResult(`连接失败: ${errMsg}`);
      message.error("测试失败");
    } finally {
      setTestLoading(false);
    }
  };

  const activeProfile = localProfiles.find((p) => p.id === activeId);
  const hasImported = (key: string) => localProfiles.some((p) => p.provider === key);

  return (
    <>
      <Drawer
        title={
          <Space>
            <RobotOutlined />
            <span>LLM 控制台</span>
            <Tag color="blue">引擎管理</Tag>
          </Space>
        }
        open={open}
        onClose={onClose}
        width={520}
        extra={
          <Button
            type="primary"
            size="small"
            icon={<PlusOutlined />}
            onClick={() => setAddOpen(true)}
          >
            自定义配置
          </Button>
        }
      >
        {/* 运行时状态 */}
        {activeProfile ? (
          <Card
            size="small"
            style={{ marginBottom: 16, background: "#f6ffed", border: "1px solid #b7eb8f" }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <CheckCircleOutlined style={{ color: "#52c41a" }} />
              <Text strong>当前活跃</Text>
            </div>
            <Descriptions size="small" column={2} style={{ marginTop: 8 }}>
              <Descriptions.Item label="名称">{activeProfile.name}</Descriptions.Item>
              <Descriptions.Item label="厂商">
                <Tag>{activeProfile.provider}</Tag>
              </Descriptions.Item>
              <Descriptions.Item label="模型">{activeProfile.model}</Descriptions.Item>
              <Descriptions.Item label="温度">{activeProfile.temperature}</Descriptions.Item>
            </Descriptions>
          </Card>
        ) : (
          <Card size="small" style={{ marginBottom: 16, background: "#fff2f0" }}>
            <Space>
              <CloseCircleOutlined style={{ color: "#ff4d4f" }} />
              <Text type="secondary">未配置活跃模型，请先导入预设或自定义配置</Text>
            </Space>
          </Card>
        )}

        {/* 厂商预设快速导入 */}
        <div style={{ marginBottom: 16 }}>
          <Text strong style={{ display: "block", marginBottom: 8 }}>
            厂商预设快速导入
          </Text>
          <Text type="secondary" style={{ fontSize: 12 }}>
            一键导入常用 LLM 厂商的默认配置，导入后可自行修改 API Key 和模型名
          </Text>
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, marginTop: 8 }}>
            {LLM_PRESETS.map((preset) => (
              <Button
                key={preset.key}
                block
                icon={hasImported(preset.key) ? <CheckCircleOutlined /> : <PlusOutlined />}
                onClick={() => handleImportPreset(preset.key)}
                disabled={hasImported(preset.key)}
                type={hasImported(preset.key) ? "dashed" : "default"}
                style={{ fontSize: 12, height: 36 }}
              >
                {preset.label}
                {hasImported(preset.key) && " (已导入)"}
              </Button>
            ))}
          </div>
        </div>

        <Divider style={{ margin: "12px 0" }} />

        {/* 已配置列表 */}
        <div>
          <Text strong style={{ display: "block", marginBottom: 8 }}>
            已配置档案 ({localProfiles.length})
          </Text>
          {localProfiles.length === 0 ? (
            <Text type="secondary" style={{ fontSize: 12 }}>
              暂无配置档案
            </Text>
          ) : (
            localProfiles.map((p) => (
              <Card
                key={p.id}
                size="small"
                style={{ marginBottom: 8 }}
                styles={{ body: { padding: 10 } }}
              >
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                  }}
                >
                  <Space size={4}>
                    {p.is_active && (
                      <Tag color="blue" style={{ fontSize: 10, lineHeight: "16px" }}>
                        活跃
                      </Tag>
                    )}
                    <Text strong style={{ fontSize: 13 }}>
                      {p.name}
                    </Text>
                    <Tag style={{ fontSize: 10 }}>{p.provider}</Tag>
                    <Text
                      type="secondary"
                      style={{ fontSize: 11, maxWidth: 140 }}
                      ellipsis
                    >
                      {p.model}
                    </Text>
                  </Space>
                  <Space size={2}>
                    <Button
                      size="small"
                      type="link"
                      style={{ fontSize: 11 }}
                      onClick={() => {
                        setTestProfileId(p.id);
                        setTestOpen(true);
                      }}
                    >
                      测试
                    </Button>
                    {!p.is_active && (
                      <Button
                        size="small"
                        type="link"
                        style={{ fontSize: 11 }}
                        onClick={() => handleSetActive(p.id)}
                      >
                        启用
                      </Button>
                    )}
                    <Popconfirm
                      title="确定删除？"
                      onConfirm={() => handleDelete(p.id)}
                    >
                      <Button size="small" type="link" danger style={{ fontSize: 11 }}>
                        删除
                      </Button>
                    </Popconfirm>
                  </Space>
                </div>
              </Card>
            ))
          )}
        </div>
      </Drawer>

      {/* 添加配置对话框 */}
      <Modal
        title="自定义 LLM 配置"
        open={addOpen}
        onOk={handleAdd}
        onCancel={() => {
          setAddOpen(false);
          form.resetFields();
        }}
        okText="添加"
        cancelText="取消"
      >
        <Form form={form} layout="vertical" style={{ marginTop: 12 }}>
          <Form.Item name="name" label="配置名称" rules={[{ required: true }]}>
            <Input placeholder="例如：主写作模型" />
          </Form.Item>
          <Form.Item name="provider" label="厂商" initialValue="custom">
            <Select
              options={[
                { label: "OpenAI", value: "openai" },
                { label: "Anthropic", value: "anthropic" },
                { label: "火山方舟", value: "doubao" },
                { label: "DeepSeek", value: "deepseek" },
                { label: "自定义", value: "custom" },
              ]}
            />
          </Form.Item>
          <Form.Item name="model" label="模型名称" rules={[{ required: true }]}>
            <Input placeholder="gpt-4o / deepseek-v4-pro" />
          </Form.Item>
          <Form.Item name="api_key" label="API Key">
            <Input.Password placeholder="sk-..." />
          </Form.Item>
          <Form.Item name="base_url" label="Base URL">
            <Input placeholder="https://api.openai.com/v1" />
          </Form.Item>
        </Form>
      </Modal>

      {/* 测试对话框 */}
      <Modal
        title="测试 LLM 连接"
        open={testOpen}
        onCancel={() => setTestOpen(false)}
        footer={
          <Space>
            <Button onClick={() => setTestOpen(false)}>关闭</Button>
            <Button type="primary" loading={testLoading} onClick={handleTest} icon={<ThunderboltOutlined />}>
              发送测试
            </Button>
          </Space>
        }
      >
        <TextArea
          value={testPrompt}
          onChange={(e) => setTestPrompt(e.target.value)}
          rows={3}
          placeholder="输入测试 Prompt…"
          style={{ marginBottom: 12 }}
        />
        {testResult && (
          <div
            style={{
              padding: 12,
              background: "#f5f5f5",
              borderRadius: 6,
              maxHeight: 200,
              overflow: "auto",
              fontSize: 13,
              lineHeight: 1.6,
              whiteSpace: "pre-wrap",
            }}
          >
            {testResult}
          </div>
        )}
      </Modal>
    </>
  );
};

export default LLMControlPanel;